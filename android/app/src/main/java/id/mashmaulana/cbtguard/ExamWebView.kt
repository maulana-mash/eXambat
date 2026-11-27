package id.mashmaulana.cbtguard

import android.content.Context
import android.util.AttributeSet
import android.view.ActionMode
import android.webkit.WebView

/**
 * Hardened WebView subclass for CBT mode.
 * Suppresses Android's native text-selection ActionMode completely so students cannot
 * trigger Copy, Share, Translate, Web Search, or Google AI popups by highlighting questions.
 */
class ExamWebView @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
    defStyleAttr: Int = android.R.attr.webViewStyle
) : WebView(context, attrs, defStyleAttr) {

    init {
        isLongClickable = false
        setOnLongClickListener { true }
        isHapticFeedbackEnabled = false
    }

    override fun startActionMode(callback: ActionMode.Callback?): ActionMode? {
        return null
    }

    override fun startActionMode(callback: ActionMode.Callback?, type: Int): ActionMode? {
        return null
    }
}
