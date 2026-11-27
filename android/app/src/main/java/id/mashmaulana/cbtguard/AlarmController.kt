package id.mashmaulana.cbtguard

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioTrack
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.PI
import kotlin.math.sin

/**
 * Generates an unmistakable dual-tone emergency siren routed through STREAM_ALARM
 * at maximum volume, ensuring it sounds even when the student's media/ringer is muted.
 */
class AlarmController(context: Context) {

    private val audioManager = context.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private val running = AtomicBoolean(false)
    private var workerThread: Thread? = null
    private var previousAlarmVolume: Int = -1

    fun isActive(): Boolean = running.get()

    fun startSiren() {
        if (!running.compareAndSet(false, true)) return

        try {
            previousAlarmVolume = audioManager.getStreamVolume(AudioManager.STREAM_ALARM)
            val maxVol = audioManager.getStreamMaxVolume(AudioManager.STREAM_ALARM)
            audioManager.setStreamVolume(AudioManager.STREAM_ALARM, maxVol, 0)
        } catch (_: Exception) {
            // Some OEM devices restrict volume modification without DND access; AudioTrack still plays
        }

        workerThread = Thread {
            val sampleRate = 22050
            val chunkSamples = sampleRate / 10 // 100ms chunks
            val buffer = ShortArray(chunkSamples)

            val minBuf = AudioTrack.getMinBufferSize(
                sampleRate,
                AudioFormat.CHANNEL_OUT_MONO,
                AudioFormat.ENCODING_PCM_16BIT
            )
            val track = AudioTrack.Builder()
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_ALARM)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                        .build()
                )
                .setAudioFormat(
                    AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                        .setSampleRate(sampleRate)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                        .build()
                )
                .setBufferSizeInBytes(maxOf(minBuf, chunkSamples * 2))
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build()

            try {
                track.play()
                var tick = 0
                var phase = 0.0
                while (running.get()) {
                    // Alternate between 920 Hz and 1280 Hz every 300ms
                    val freq = if ((tick / 3) % 2 == 0) 920.0 else 1280.0
                    val step = 2.0 * PI * freq / sampleRate
                    for (i in 0 until chunkSamples) {
                        val s = sin(phase)
                        val clipped = (s * 1.4).coerceIn(-0.95, 0.95)
                        buffer[i] = (clipped * Short.MAX_VALUE).toInt().toShort()
                        phase += step
                        if (phase > 2.0 * PI) phase -= 2.0 * PI
                    }
                    track.write(buffer, 0, chunkSamples)
                    tick++
                }
            } catch (_: Exception) {
            } finally {
                try {
                    track.stop()
                    track.release()
                } catch (_: Exception) {
                }
            }
        }.apply {
            name = "cbt-alarm-siren"
            isDaemon = true
            start()
        }
    }

    fun stopSiren() {
        if (!running.compareAndSet(true, false)) return
        workerThread = null
        if (previousAlarmVolume >= 0) {
            try {
                audioManager.setStreamVolume(AudioManager.STREAM_ALARM, previousAlarmVolume, 0)
            } catch (_: Exception) {
            }
            previousAlarmVolume = -1
        }
    }
}
