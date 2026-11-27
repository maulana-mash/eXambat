package id.mashmaulana.cbtguard

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PorterDuff
import android.graphics.PorterDuffXfermode
import android.graphics.RectF
import android.util.AttributeSet
import android.view.View

/**
 * Renders a crisp dark scrim surrounding a transparent rounded QR viewfinder window
 * with warm terracotta corner brackets, matching eXambat's tactile visual language.
 */
class ViewfinderOverlayView @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
    defStyleAttr: Int = 0
) : View(context, attrs, defStyleAttr) {

    private val scrimPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#9918181B")
        style = Paint.Style.FILL
    }

    private val clearPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        xfermode = PorterDuffXfermode(PorterDuff.Mode.CLEAR)
    }

    private val bracketPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#F97316")
        style = Paint.Style.STROKE
        strokeWidth = 8f
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }

    private val subtleBorderPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#44FAF9F6")
        style = Paint.Style.STROKE
        strokeWidth = 2f
    }

    private val holeRect = RectF()
    private val cornerPath = Path()

    init {
        setLayerType(LAYER_TYPE_SOFTWARE, null)
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = width.toFloat()
        val h = height.toFloat()
        val dp = resources.displayMetrics.density
        // Keep >= 68dp horizontal margin so the right-hand 44dp vertical icon stack (12dp + 44dp = 56dp) never touches the QR box
        val maxW = (w - 136f * dp).coerceAtLeast(136f * dp)
        val topSafe = 24f * dp
        val bottomSafe = 54f * dp
        val availH = (h - topSafe - bottomSafe).coerceAtLeast(136f * dp)
        val boxSize = minOf(maxW, availH, 200f * dp)
        val left = (w - boxSize) / 2f
        val top = topSafe + (availH - boxSize) / 2f
        val right = left + boxSize
        val bottom = top + boxSize
        val radius = 24f

        holeRect.set(left, top, right, bottom)
        canvas.drawRect(0f, 0f, w, h, scrimPaint)
        canvas.drawRoundRect(holeRect, radius, radius, clearPaint)
        canvas.drawRoundRect(holeRect, radius, radius, subtleBorderPaint)

        val arm = boxSize * 0.16f
        cornerPath.reset()
        // Top-left
        cornerPath.moveTo(left, top + arm)
        cornerPath.lineTo(left, top + radius)
        cornerPath.quadTo(left, top, left + radius, top)
        cornerPath.lineTo(left + arm, top)
        // Top-right
        cornerPath.moveTo(right - arm, top)
        cornerPath.lineTo(right - radius, top)
        cornerPath.quadTo(right, top, right, top + radius)
        cornerPath.lineTo(right, top + arm)
        // Bottom-right
        cornerPath.moveTo(right, bottom - arm)
        cornerPath.lineTo(right, bottom - radius)
        cornerPath.quadTo(right, bottom, right - radius, bottom)
        cornerPath.lineTo(right - arm, bottom)
        // Bottom-left
        cornerPath.moveTo(left + arm, bottom)
        cornerPath.lineTo(left + radius, bottom)
        cornerPath.quadTo(left, bottom, left, bottom - radius)
        cornerPath.lineTo(left, bottom - arm)

        canvas.drawPath(cornerPath, bracketPaint)
    }
}
