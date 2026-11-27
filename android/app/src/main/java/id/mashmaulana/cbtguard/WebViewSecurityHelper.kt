package id.mashmaulana.cbtguard

import android.annotation.SuppressLint
import android.content.Context
import android.webkit.CookieManager
import android.webkit.WebSettings
import android.webkit.WebStorage
import android.webkit.WebView
import androidx.webkit.WebSettingsCompat
import androidx.webkit.WebViewFeature

object WebViewSecurityHelper {
    private const val PREF_NAME = "exambat_prefs"
    private const val KEY_GOOGLE_SIGNED_IN = "google_signed_in"

    fun isGoogleSignedIn(context: Context): Boolean {
        return context.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
            .getBoolean(KEY_GOOGLE_SIGNED_IN, false)
    }

    fun setGoogleSignedIn(context: Context, signedIn: Boolean) {
        context.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
            .edit()
            .putBoolean(KEY_GOOGLE_SIGNED_IN, signedIn)
            .apply()
    }

    fun clearGoogleSession(context: Context, webView: WebView? = null, onDone: (() -> Unit)? = null) {
        setGoogleSignedIn(context, false)
        try {
            WebStorage.getInstance().deleteAllData()
        } catch (_: Exception) {
        }
        val cm = CookieManager.getInstance()
        cm.removeAllCookies {
            cm.flush()
            onDone?.invoke()
        }
        webView?.apply {
            clearCache(true)
            clearHistory()
            clearFormData()
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    fun configureForGoogleAuth(webView: WebView) {
        val settings = webView.settings
        settings.javaScriptEnabled = true
        settings.domStorageEnabled = true
        settings.javaScriptCanOpenWindowsAutomatically = true
        settings.setSupportMultipleWindows(false)
        settings.mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE

        // Sanitize User-Agent so Google OAuth treats WebView like standard Chrome Mobile
        val rawUa = settings.userAgentString
        val sanitized = rawUa
            .replace("; wv", "")
            .replace(Regex("Version/\\d+\\.\\d+\\s*"), "")
        settings.userAgentString = sanitized

        // Suppress WebView's X-Requested-With package header that triggers Google OAuth blocks
        if (WebViewFeature.isFeatureSupported(WebViewFeature.REQUESTED_WITH_HEADER_ALLOW_LIST)) {
            try {
                WebSettingsCompat.setRequestedWithHeaderOriginAllowList(settings, emptySet())
            } catch (_: Exception) {
            }
        }

        val cm = CookieManager.getInstance()
        cm.setAcceptCookie(true)
        cm.setAcceptThirdPartyCookies(webView, true)
    }
}
