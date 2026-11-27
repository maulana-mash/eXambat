package id.mashmaulana.cbtguard

import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.SpannableString
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import id.mashmaulana.cbtguard.databinding.ActivitySplashBinding

class SplashActivity : AppCompatActivity() {

    private lateinit var binding: ActivitySplashBinding

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivitySplashBinding.inflate(layoutInflater)
        setContentView(binding.root)

        val brandText = SpannableString("eXambat")
        brandText.setSpan(
            ForegroundColorSpan(ContextCompat.getColor(this, R.color.accent_terracotta_bright)),
            1,
            2,
            Spanned.SPAN_EXCLUSIVE_EXCLUSIVE
        )
        binding.tvSplashBrand.text = brandText

        // Warm up Rust native core while preserving saved Google pre-login cookies
        try {
            RustBridge.nativeIsFormSubmitted("https://docs.google.com/forms")
        } catch (e: UnsatisfiedLinkError) {
            binding.tvSplashStatus.text = "Gagal memuat mesin native Rust: ${e.message}"
            return
        }

        Handler(Looper.getMainLooper()).postDelayed({
            startActivity(Intent(this, EntryActivity::class.java))
            finish()
        }, 550)
    }
}
