package id.mashmaulana.cbtguard

import android.content.Intent
import android.os.Bundle
import android.view.View
import androidx.appcompat.app.AppCompatActivity
import id.mashmaulana.cbtguard.databinding.ActivityIdentityBinding
import java.util.UUID

object ExamExtras {
    const val MODE = "extra_mode"
    const val MODE_MANAGED = "managed"
    const val MODE_STANDALONE = "standalone"
    const val SID = "extra_sid"
    const val TITLE = "extra_title"
    const val URL = "extra_url"
    const val WS_URL = "extra_ws_url"
    const val PIN_HASH = "extra_pin_hash"
    const val STUDENT_NAME = "extra_student_name"
    const val STUDENT_ABSEN = "extra_student_absen"
    const val CLIENT_ID = "extra_client_id"
}

class IdentityActivity : AppCompatActivity() {

    private lateinit var binding: ActivityIdentityBinding

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityIdentityBinding.inflate(layoutInflater)
        setContentView(binding.root)

        val mode = intent.getStringExtra(ExamExtras.MODE) ?: ExamExtras.MODE_STANDALONE
        val sid = intent.getStringExtra(ExamExtras.SID).orEmpty()
        val title = intent.getStringExtra(ExamExtras.TITLE) ?: "Tugas CBT"
        val url = intent.getStringExtra(ExamExtras.URL).orEmpty()
        val wsUrl = intent.getStringExtra(ExamExtras.WS_URL).orEmpty()
        val pinHash = intent.getStringExtra(ExamExtras.PIN_HASH).orEmpty()

        if (url.isBlank()) {
            finish()
            return
        }

        if (mode == ExamExtras.MODE_MANAGED) {
            binding.tvTargetModeBadge.text = "Sesi Terhubung Guru ($sid)"
        } else {
            binding.tvTargetModeBadge.text = "Mode Mandiri (Tanpa Server Guru)"
        }
        binding.tvTargetTitle.text = title
        binding.tvTargetUrl.text = url

        binding.btnBackToScan.setOnClickListener {
            finish()
        }

        binding.btnStartExam.setOnClickListener {
            val name = binding.etStudentName.text?.toString()?.trim().orEmpty()
            val absen = binding.etStudentAbsen.text?.toString()?.trim().orEmpty()

            if (name.length < 2) {
                showError("Nama lengkap wajib diisi minimal 2 huruf.")
                binding.etStudentName.requestFocus()
                return@setOnClickListener
            }
            if (absen.isEmpty()) {
                showError("Nomor absen wajib diisi.")
                binding.etStudentAbsen.requestFocus()
                return@setOnClickListener
            }

            binding.tvIdentityError.visibility = View.GONE
            val examIntent = Intent(this, ExamLockActivity::class.java).apply {
                putExtra(ExamExtras.MODE, mode)
                putExtra(ExamExtras.SID, sid)
                putExtra(ExamExtras.TITLE, title)
                putExtra(ExamExtras.URL, url)
                putExtra(ExamExtras.WS_URL, wsUrl)
                putExtra(ExamExtras.PIN_HASH, pinHash)
                putExtra(ExamExtras.STUDENT_NAME, name)
                putExtra(ExamExtras.STUDENT_ABSEN, absen)
                putExtra(ExamExtras.CLIENT_ID, UUID.randomUUID().toString())
            }
            startActivity(examIntent)
            finish()
        }
    }

    private fun showError(msg: String) {
        binding.tvIdentityError.text = msg
        binding.tvIdentityError.visibility = View.VISIBLE
    }
}
