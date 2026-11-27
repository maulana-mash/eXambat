package id.mashmaulana.cbtguard

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat

/**
 * Keeps the high-volume STREAM_ALARM siren sounding even if the student switches to Home
 * or opens another app during a locked exam, without forcing OS Screen Pinning Lock Screen resets.
 */
class AlarmForegroundService : Service() {

    private var alarmController: AlarmController? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                alarmController?.stopSiren()
                stopForeground(STOP_FOREGROUND_REMOVE)
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_START -> {
                val reason = intent.getStringExtra(EXTRA_REASON)
                    ?: "Terdeteksi meninggalkan layar ujian."
                ensureChannel()
                val returnIntent = Intent(this, ExamLockActivity::class.java).apply {
                    addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
                }
                val pi = PendingIntent.getActivity(
                    this,
                    101,
                    returnIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )
                val notif = NotificationCompat.Builder(this, CHANNEL_ID)
                    .setSmallIcon(R.drawable.ic_alert)
                    .setContentTitle("Peringatan Pelanggaran eXambat")
                    .setContentText("$reason Ketuk untuk kembali ke layar ujian.")
                    .setPriority(NotificationCompat.PRIORITY_HIGH)
                    .setOngoing(true)
                    .setContentIntent(pi)
                    .build()

                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    startForeground(
                        NOTIF_ID,
                        notif,
                        ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
                    )
                } else {
                    startForeground(NOTIF_ID, notif)
                }

                if (alarmController == null) {
                    alarmController = AlarmController(this)
                }
                alarmController?.startSiren()
            }
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        alarmController?.stopSiren()
        alarmController = null
        super.onDestroy()
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            if (nm.getNotificationChannel(CHANNEL_ID) == null) {
                val ch = NotificationChannel(
                    CHANNEL_ID,
                    "Peringatan Ujian eXambat",
                    NotificationManager.IMPORTANCE_HIGH
                ).apply {
                    description = "Sirine aktif saat siswa meninggalkan layar ujian tanpa izin."
                }
                nm.createNotificationChannel(ch)
            }
        }
    }

    companion object {
        private const val CHANNEL_ID = "exambat_alarm_channel"
        private const val NOTIF_ID = 4109
        const val ACTION_START = "id.mashmaulana.cbtguard.ACTION_START_ALARM"
        const val ACTION_STOP = "id.mashmaulana.cbtguard.ACTION_STOP_ALARM"
        const val EXTRA_REASON = "extra_reason"

        fun start(context: Context, reason: String) {
            val i = Intent(context, AlarmForegroundService::class.java).apply {
                action = ACTION_START
                putExtra(EXTRA_REASON, reason)
            }
            try {
                ContextCompat.startForegroundService(context, i)
            } catch (_: Exception) {
                // Fallback if OS temporarily restricts background start
            }
        }

        fun stop(context: Context) {
            val i = Intent(context, AlarmForegroundService::class.java).apply {
                action = ACTION_STOP
            }
            try {
                context.startService(i)
            } catch (_: Exception) {
            }
        }
    }
}
