package id.mashmaulana.cbtguard

import android.graphics.Bitmap
import android.os.Bundle
import android.view.View
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import id.mashmaulana.cbtguard.databinding.ActivityGoogleLoginBinding

/**
 * Calm pre-exam Google Account sign-in screen (no kiosk lock or alarm active).
 * Students sign in once with their school Google account; cookies persist inside eXambat's
 * isolated WebView sandbox so Google Forms open immediately already signed in.
 */
class GoogleLoginActivity : AppCompatActivity() {

    private lateinit var binding: ActivityGoogleLoginBinding

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityGoogleLoginBinding.inflate(layoutInflater)
        setContentView(binding.root)

        binding.btnLoginBack.setOnClickListener {
            CookieManager.getInstance().flush()
            finish()
        }

        binding.btnLoginSaveDone.setOnClickListener {
            CookieManager.getInstance().flush()
            WebViewSecurityHelper.setGoogleSignedIn(this, true)
            Toast.makeText(this, "Sesi akun Google disimpan di eXambat.", Toast.LENGTH_SHORT).show()
            finish()
        }

        binding.btnLoginLogout.setOnClickListener {
            WebViewSecurityHelper.clearGoogleSession(this, binding.loginWebView) {
                runOnUiThread {
                    Toast.makeText(this, "Akun Google telah dikeluarkan.", Toast.LENGTH_SHORT).show()
                    binding.loginWebView.loadUrl(GOOGLE_LOGIN_URL)
                }
            }
        }

        WebViewSecurityHelper.configureForGoogleAuth(binding.loginWebView)

        binding.loginWebView.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView?, newProgress: Int) {
                if (newProgress in 1..99) {
                    binding.progressLoginLoad.visibility = View.VISIBLE
                    binding.progressLoginLoad.progress = newProgress
                } else {
                    binding.progressLoginLoad.visibility = View.GONE
                }
            }
        }

        binding.loginWebView.webViewClient = object : WebViewClient() {
            override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                if (!url.isNullOrBlank()) {
                    checkSignedInDestination(url)
                }
            }

            override fun onPageFinished(view: WebView?, url: String?) {
                CookieManager.getInstance().flush()
                if (!url.isNullOrBlank()) {
                    checkSignedInDestination(url)
                }
            }
        }

        binding.loginWebView.loadUrl(GOOGLE_LOGIN_URL)
    }

    private fun checkSignedInDestination(url: String) {
        val lower = url.lowercase()
        if (lower.startsWith("https://myaccount.google.com")
            || lower.startsWith("https://www.google.com/settings")
        ) {
            if (!WebViewSecurityHelper.isGoogleSignedIn(this)) {
                WebViewSecurityHelper.setGoogleSignedIn(this, true)
                CookieManager.getInstance().flush()
                Toast.makeText(
                    this,
                    "Login Google berhasil! Tekan 'Simpan' di kanan atas untuk kembali.",
                    Toast.LENGTH_LONG
                ).show()
            }
        }
    }

    override fun onDestroy() {
        CookieManager.getInstance().flush()
        binding.loginWebView.destroy()
        super.onDestroy()
    }

    companion object {
        private const val GOOGLE_LOGIN_URL =
            "https://accounts.google.com/ServiceLogin?continue=https://myaccount.google.com/"
    }
}
