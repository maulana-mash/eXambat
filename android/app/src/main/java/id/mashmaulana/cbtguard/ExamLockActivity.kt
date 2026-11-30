package id.mashmaulana.cbtguard

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.view.LayoutInflater
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.CheckBox
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.OptIn
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.camera.core.CameraSelector
import androidx.camera.core.ExperimentalGetImage
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.core.content.ContextCompat
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import com.google.android.material.textfield.TextInputEditText
import com.google.mlkit.vision.barcode.BarcodeScannerOptions
import com.google.mlkit.vision.barcode.BarcodeScanning
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.common.InputImage
import id.mashmaulana.cbtguard.databinding.ActivityExamBinding
import org.json.JSONObject
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

class ExamLockActivity : AppCompatActivity(), RustEventListener {

    private lateinit var binding: ActivityExamBinding

    private var mode: String = ExamExtras.MODE_STANDALONE
    private var sid: String = ""
    private var examTitle: String = ""
    private var examRootUrl: String = ""
    private var wsUrl: String = ""
    private var pinHash: String = ""
    private var studentName: String = ""
    private var studentAbsen: String = ""
    private var clientId: String = ""

    private var startedAtElapsedMs: Long = 0L
    private var examArmedAtElapsedMs: Long = 0L
    private var lanConnected: Boolean = false
    private var formSubmitted: Boolean = false
    private var violationCount: Int = 0
    private var exitAllowed: Boolean = false
    private var suppressViolationWatch: Boolean = false
    private var violationTriggeredThisPause: Boolean = false

    private var waitingDialog: AlertDialog? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // Block screenshots, screen recording, and Google Lens / Circle-to-Search
        window.addFlags(
            WindowManager.LayoutParams.FLAG_SECURE or
                WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
        )

        binding = ActivityExamBinding.inflate(layoutInflater)
        setContentView(binding.root)

        val now = SystemClock.elapsedRealtime()
        startedAtElapsedMs = now
        // Grace period prevents startup animations or system bar transitions from misfiring alarm
        examArmedAtElapsedMs = now + 2500L

        mode = intent.getStringExtra(ExamExtras.MODE) ?: ExamExtras.MODE_STANDALONE
        sid = intent.getStringExtra(ExamExtras.SID).orEmpty()
        examTitle = intent.getStringExtra(ExamExtras.TITLE) ?: "Tugas eXambat"
        examRootUrl = intent.getStringExtra(ExamExtras.URL).orEmpty()
        wsUrl = intent.getStringExtra(ExamExtras.WS_URL).orEmpty()
        pinHash = intent.getStringExtra(ExamExtras.PIN_HASH).orEmpty()
        studentName = intent.getStringExtra(ExamExtras.STUDENT_NAME).orEmpty()
        studentAbsen = intent.getStringExtra(ExamExtras.STUDENT_ABSEN).orEmpty()
        clientId = intent.getStringExtra(ExamExtras.CLIENT_ID).orEmpty()

        if (examRootUrl.isBlank()) {
            finish()
            return
        }

        binding.tvExamStudentInfo.text = "#$studentAbsen $studentName"
        updateHeaderStatus()

        setupBackBlocker()
        setupControls()
        setupWebView()
        applyImmersiveMode()

        if (mode == ExamExtras.MODE_MANAGED && wsUrl.isNotBlank()) {
            RustBridge.nativeStartSessionClient(
                wsUrl = wsUrl,
                sid = sid,
                clientId = clientId,
                name = studentName,
                absen = studentAbsen,
                callback = this
            )
        }

        binding.examWebView.loadUrl(examRootUrl)
    }

    private fun isGuardArmed(): Boolean {
        return SystemClock.elapsedRealtime() >= examArmedAtElapsedMs &&
            !exitAllowed &&
            !suppressViolationWatch
    }

    override fun onResume() {
        super.onResume()
        violationTriggeredThisPause = false
        applyImmersiveMode()
    }

    override fun onUserLeaveHint() {
        super.onUserLeaveHint()
        if (isGuardArmed() && !violationTriggeredThisPause) {
            violationTriggeredThisPause = true
            triggerViolation("Menekan tombol Home atau berpindah aplikasi")
        }
    }

    override fun onStop() {
        super.onStop()
        if (isGuardArmed() && !isChangingConfigurations && !isFinishing && !violationTriggeredThisPause) {
            violationTriggeredThisPause = true
            triggerViolation("Meninggalkan layar ujian ke aplikasi lain")
        }
    }

    @Deprecated("Deprecated in Android API 26+")
    override fun onMultiWindowModeChanged(isInMultiWindowMode: Boolean) {
        super.onMultiWindowModeChanged(isInMultiWindowMode)
        if (isInMultiWindowMode && !exitAllowed) {
            triggerViolation("Membuka mode layar terbagi (Split Screen)")
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        if (exitAllowed) {
            AlarmForegroundService.stop(this)
        }
        RustBridge.nativeStopSessionClient()
        waitingDialog?.dismiss()
        binding.examWebView.destroy()
    }

    // -----------------------------------------------------------------------
    // Rust Native WebSocket Callbacks (Managed LAN Mode)
    // -----------------------------------------------------------------------

    override fun onRustEvent(eventJson: String) {
        val obj = try {
            JSONObject(eventJson)
        } catch (_: Exception) {
            return
        }
        val event = obj.optString("event")
        runOnUiThread {
            when (event) {
                "connected", "joined" -> {
                    lanConnected = true
                    updateHeaderStatus()
                }
                "disconnected" -> {
                    lanConnected = false
                    updateHeaderStatus()
                }
                "exit_approved" -> {
                    val reason = obj.optString("reason", "Guru mengizinkan Anda keluar.")
                    waitingDialog?.dismiss()
                    Toast.makeText(this, reason, Toast.LENGTH_LONG).show()
                    performCleanExit()
                }
                "exit_denied" -> {
                    val reason = obj.optString("reason", "Izin keluar ditolak oleh guru.")
                    waitingDialog?.dismiss()
                    suppressViolationWatch = false
                    Toast.makeText(this, reason, Toast.LENGTH_LONG).show()
                }
                "session_closed" -> {
                    val reason = obj.optString("reason", "Sesi ujian diakhiri oleh guru.")
                    waitingDialog?.dismiss()
                    Toast.makeText(this, reason, Toast.LENGTH_LONG).show()
                    performCleanExit()
                }
                "error" -> {
                    val message = obj.optString("message", "Pesan dari server guru.")
                    Toast.makeText(this, message, Toast.LENGTH_LONG).show()
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Hardened CBT WebView + Multi-Platform SPA Quiz Observer
    // -----------------------------------------------------------------------

    inner class QuizJsBridge {
        @JavascriptInterface
        fun onQuizState(currentUrl: String, domCompleted: Boolean) {
            runOnUiThread {
                checkExamCompleted(currentUrl, domCompleted)
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun setupWebView() {
        val wv = binding.examWebView
        WebViewSecurityHelper.configureForGoogleAuth(wv)
        wv.settings.javaScriptCanOpenWindowsAutomatically = false
        wv.settings.builtInZoomControls = false
        wv.settings.displayZoomControls = false
        wv.addJavascriptInterface(QuizJsBridge(), "eXambatJs")

        wv.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView?, newProgress: Int) {
                if (newProgress in 1..99) {
                    binding.progressExamLoad.visibility = View.VISIBLE
                    binding.progressExamLoad.progress = newProgress
                } else {
                    binding.progressExamLoad.visibility = View.GONE
                }
            }
        }

        wv.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(
                view: WebView?,
                request: WebResourceRequest?
            ): Boolean {
                val target = request?.url?.toString() ?: return true
                val allowed = RustBridge.nativeIsNavigationAllowed(target, examRootUrl)
                if (!allowed) {
                    Toast.makeText(
                        this@ExamLockActivity,
                        "Tautan eksternal atau mesin pencari diblokir selama ujian.",
                        Toast.LENGTH_SHORT
                    ).show()
                    return true
                }
                return false
            }

            override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                binding.layoutWebError.visibility = View.GONE
                binding.examWebView.visibility = View.VISIBLE
                if (!url.isNullOrBlank()) {
                    checkExamCompleted(url, false)
                }
            }

            override fun onPageFinished(view: WebView?, url: String?) {
                CookieManager.getInstance().flush()
                injectAntiSelectionAndObserver(view)
                if (!url.isNullOrBlank()) {
                    checkExamCompleted(url, false)
                }
            }

            override fun onReceivedError(
                view: WebView?,
                request: WebResourceRequest?,
                error: WebResourceError?
            ) {
                if (request?.isForMainFrame == true) {
                    binding.tvWebErrorDetail.text =
                        error?.description?.toString() ?: "Periksa koneksi internet HP Anda."
                    binding.layoutWebError.visibility = View.VISIBLE
                }
            }
        }
    }

    /**
     * Injects:
     * 1) CSS + JS anti-selection & anti-copy shield (keeps typing in inputs/textareas working).
     * 2) Lightweight SPA URL + finished-screen observer for Google Forms, Kahoot, Quizizz/Wayground,
     *    Microsoft Forms, Moodle, Wordwall, and other quiz web apps.
     */
    private fun injectAntiSelectionAndObserver(webView: WebView?) {
        val js = """
            (function() {
              if (!window.__eXambatShieldApplied) {
                window.__eXambatShieldApplied = true;
                var style = document.createElement('style');
                style.textContent =
                  '*:not(input):not(textarea):not([contenteditable="true"]) {' +
                  '  -webkit-user-select: none !important;' +
                  '  user-select: none !important;' +
                  '  -webkit-touch-callout: none !important;' +
                  '}';
                (document.head || document.documentElement).appendChild(style);
                var isEditable = function(el) {
                  if (!el) return false;
                  var tag = (el.tagName || '').toUpperCase();
                  return tag === 'INPUT' || tag === 'TEXTAREA' || el.isContentEditable;
                };
                document.addEventListener('contextmenu', function(e) { e.preventDefault(); }, true);
                document.addEventListener('copy', function(e) { e.preventDefault(); }, true);
                document.addEventListener('cut', function(e) { e.preventDefault(); }, true);
                document.addEventListener('selectstart', function(e) {
                  if (!isEditable(e.target)) { e.preventDefault(); }
                }, true);
                document.addEventListener('dragstart', function(e) { e.preventDefault(); }, true);
              }
              window.__eXambatDoneStreak = 0;
              if (!window.__eXambatObserver) {
                var donePhrases = [
                  'jawaban anda telah direkam',
                  'tanggapan anda telah direkam',
                  'tanggapan anda telah dicatat',
                  'your response has been recorded',
                  'thanks! your response was submitted',
                  'terima kasih! tanggapan anda',
                  'quiz complete',
                  'you finished!'
                ];
                var alreadyRespondedPhrases = [
                  'anda sudah menanggapi',
                  "you've already responded",
                  'you have already responded',
                  'anda hanya dapat mengisi formulir ini sekali',
                  'you can fill out this form only once',
                  'tanggapan anda sudah terekam'
                ];
                var postSubmitPhrases = [
                  'lihat skor',
                  'view score',
                  'kirim jawaban lain',
                  'submit another response',
                  'edit tanggapan',
                  'edit your response',
                  'lihat tanggapan sebelumnya',
                  'see previous responses'
                ];
                var closedPhrases = [
                  'tidak lagi menerima tanggapan',
                  'no longer accepting responses',
                  'formulir tidak lagi menerima',
                  'anda memerlukan izin',
                  'you need permission'
                ];
                var actionLabels = [
                  'kirim',
                  'submit',
                  'berikutnya',
                  'next',
                  'kembali',
                  'back',
                  'kosongkan formulir',
                  'clear form'
                ];
                var isVisible = function(el) {
                  if (!el) return false;
                  var st = window.getComputedStyle ? window.getComputedStyle(el) : null;
                  if (st && (st.display === 'none' || st.visibility === 'hidden' || st.opacity === '0')) return false;
                  var r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
                  return !!(r && (r.width > 0 || r.height > 0));
                };
                var hasVisible = function(sel) {
                  var list = document.querySelectorAll(sel);
                  for (var i = 0; i < list.length; i++) {
                    if (isVisible(list[i])) return true;
                  }
                  return false;
                };
                var hasNavOrSubmitButton = function() {
                  if (hasVisible('button[type="submit"], input[type="submit"], [role="button"][jsname="OCpkoe"], [role="button"][jsname="M2UYVd"], [role="button"][jsname="eVxbfd"]')) {
                    return true;
                  }
                  var btns = document.querySelectorAll('button, [role="button"]');
                  for (var i = 0; i < btns.length; i++) {
                    if (!isVisible(btns[i])) continue;
                    var txt = (btns[i].innerText || btns[i].textContent || '').replace(/\s+/g, ' ').trim().toLowerCase();
                    var aria = (btns[i].getAttribute('aria-label') || '').replace(/\s+/g, ' ').trim().toLowerCase();
                    if (actionLabels.indexOf(txt) !== -1 || actionLabels.indexOf(aria) !== -1) {
                      return true;
                    }
                  }
                  return false;
                };
                var hasAnyPhrase = function(text, list) {
                  return list.some(function(p) { return text.indexOf(p) !== -1; });
                };
                window.__eXambatObserver = setInterval(function() {
                  try {
                    var href = window.location.href || '';
                    if (document.readyState !== 'complete') {
                      window.__eXambatDoneStreak = 0;
                      return;
                    }
                    var host = (window.location.hostname || '').toLowerCase();
                    var path = (window.location.pathname || '').toLowerCase();
                    while (path.length > 1 && path.charAt(path.length - 1) === '/') {
                      path = path.slice(0, -1);
                    }
                    var isGoogleForms = host === 'docs.google.com' && path.indexOf('/forms/') !== -1;
                    var isGoogleFormResponse = isGoogleForms && path.endsWith('/formresponse');
                    var bodyTxt = (document.body && document.body.innerText || '').toLowerCase();
                    var hasActionBtn = hasNavOrSubmitButton();
                    var hasActiveInputs = hasVisible(
                      'textarea, input:not([type="hidden"]):not([type="button"]):not([type="submit"]):not([type="reset"]), select, [role="radiogroup"], [role="radio"], [role="checkbox"], [role="listbox"]'
                    );
                    var rawDone = false;
                    if (isGoogleForms) {
                      var hasActiveGoogleForm = hasVisible('form[action*="formResponse"], form[action*="formresponse"], form [role="listitem"]');
                      var isClosedOrLocked = hasAnyPhrase(bodyTxt, closedPhrases);
                      if (!hasActionBtn && !hasActiveInputs && !hasActiveGoogleForm && !isClosedOrLocked) {
                        var alreadyDone = hasAnyPhrase(bodyTxt, alreadyRespondedPhrases);
                        var standardDone = hasAnyPhrase(bodyTxt, donePhrases);
                        var hasConfirmBox = hasVisible('.vHW8K, .freebirdFormviewerViewResponseConfirmationMessage, .freebirdFormviewerViewResponseConfirmContentContainer');
                        var hasPostLink = hasAnyPhrase(bodyTxt, postSubmitPhrases);
                        var hasFormHeading = hasVisible('[role="heading"], .F9yp7e, .freebirdFormviewerViewHeaderTitle') && bodyTxt.trim().length > 20;
                        rawDone = alreadyDone || standardDone || (isGoogleFormResponse && (hasConfirmBox || hasPostLink || hasFormHeading));
                      }
                    } else {
                      rawDone = !hasActionBtn && !hasActiveInputs && hasAnyPhrase(bodyTxt, donePhrases);
                    }
                    if (rawDone) {
                      window.__eXambatDoneStreak = (window.__eXambatDoneStreak || 0) + 1;
                    } else {
                      window.__eXambatDoneStreak = 0;
                    }
                    var domDone = window.__eXambatDoneStreak >= 2;
                    if (window.eXambatJs && window.eXambatJs.onQuizState) {
                      window.eXambatJs.onQuizState(href, domDone);
                    }
                  } catch (e) {}
                }, 1000);
              }
            })();
        """.trimIndent()
        webView?.evaluateJavascript(js, null)
    }

    private fun checkExamCompleted(url: String, domCompleted: Boolean) {
        if (!formSubmitted && (domCompleted || RustBridge.nativeIsFormSubmitted(url))) {
            formSubmitted = true
            updateHeaderStatus()
            if (mode == ExamExtras.MODE_MANAGED) {
                val msg = JSONObject()
                    .put("type", "form_submitted")
                    .put("client_id", clientId)
                    .toString()
                RustBridge.nativeSendClientMessage(msg)
            }
            Toast.makeText(
                this,
                "Tugas atau kuis terdeteksi selesai terkirim.",
                Toast.LENGTH_SHORT
            ).show()
        }
    }

    // -----------------------------------------------------------------------
    // Controls & Clean Exit Flows (Zero False Alarms!)
    // -----------------------------------------------------------------------

    private fun setupControls() {
        binding.btnExamReload.setOnClickListener {
            binding.layoutWebError.visibility = View.GONE
            binding.examWebView.reload()
        }

        binding.btnRetryWeb.setOnClickListener {
            binding.layoutWebError.visibility = View.GONE
            binding.examWebView.reload()
        }

        binding.btnSilenceAlarm.setOnClickListener {
            AlarmForegroundService.stop(this)
            binding.layoutAlarmBanner.visibility = View.GONE
            applyImmersiveMode()
        }

        binding.btnExamExit.setOnClickListener {
            handleExitRequestedByStudent()
        }
    }

    private fun setupBackBlocker() {
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                if (binding.examWebView.canGoBack()) {
                    binding.examWebView.goBack()
                } else {
                    Toast.makeText(
                        this@ExamLockActivity,
                        "Gunakan tombol Keluar di sudut kanan atas untuk mengakhiri sesi.",
                        Toast.LENGTH_SHORT
                    ).show()
                }
            }
        })
    }

    private fun handleExitRequestedByStudent() {
        if (mode == ExamExtras.MODE_MANAGED) {
            showManagedExitOptionsDialog()
        } else {
            if (formSubmitted) {
                showSummaryCardAndExit(completed = true)
            } else {
                showStandaloneConfirmDialog()
            }
        }
    }

    private fun showManagedExitOptionsDialog() {
        suppressViolationWatch = true
        val view = LayoutInflater.from(this).inflate(R.layout.dialog_exit_options, null)
        val tvDesc = view.findViewById<TextView>(R.id.tvExitSheetDesc)
        val btnLan = view.findViewById<Button>(R.id.btnOptRequestLan)
        val btnQrPin = view.findViewById<Button>(R.id.btnOptScanQrOrPin)

        if (lanConnected) {
            tvDesc.text = "Terhubung ke PC Guru ($sid). Anda bisa meminta izin langsung lewat Wi-Fi LAN atau memindai QR Keluar / PIN Offline."
            btnLan.isEnabled = true
        } else {
            tvDesc.text = "Koneksi LAN ke PC Guru tidak aktif ($sid). Gunakan Pindai QR Keluar atau masukkan PIN Offline dari layar guru."
            btnLan.isEnabled = false
            btnLan.text = "LAN Guru Tidak Terhubung"
        }

        var nextDialogPending = false
        val dialog = MaterialAlertDialogBuilder(this)
            .setTitle("Akhiri Sesi Ujian")
            .setView(view)
            .setNegativeButton("Batal") { d, _ -> d.dismiss() }
            .create()

        btnLan.setOnClickListener {
            nextDialogPending = true
            dialog.dismiss()
            sendLiveExitRequestToTeacher()
        }

        btnQrPin.setOnClickListener {
            nextDialogPending = true
            dialog.dismiss()
            showOfflinePinExitDialog()
        }

        dialog.setOnDismissListener {
            if (!nextDialogPending) {
                suppressViolationWatch = false
            }
        }
        dialog.show()
    }

    private fun sendLiveExitRequestToTeacher() {
        suppressViolationWatch = true
        val msg = JSONObject()
            .put("type", "request_exit")
            .put("client_id", clientId)
            .put("form_submitted", formSubmitted)
            .toString()
        RustBridge.nativeSendClientMessage(msg)

        var switchingToOffline = false
        waitingDialog?.dismiss()
        waitingDialog = MaterialAlertDialogBuilder(this)
            .setTitle("Menunggu Persetujuan Guru")
            .setMessage(
                "Permintaan izin keluar telah dikirim ke laptop guru. Tetap di layar ini sampai guru menekan Izinkan Keluar."
            )
            .setCancelable(false)
            .setNegativeButton("Batal") { d, _ ->
                d.dismiss()
                suppressViolationWatch = false
            }
            .setNeutralButton("Scan QR / PIN Offline") { d, _ ->
                switchingToOffline = true
                d.dismiss()
                showOfflinePinExitDialog()
            }
            .setOnDismissListener {
                if (!switchingToOffline && !exitAllowed) {
                    suppressViolationWatch = false
                }
            }
            .show()
    }

    private fun showOfflinePinExitDialog() {
        suppressViolationWatch = true
        val view = LayoutInflater.from(this).inflate(R.layout.dialog_pin_exit, null)
        val etPin = view.findViewById<TextInputEditText>(R.id.etOfflinePin)
        val tvError = view.findViewById<TextView>(R.id.tvPinError)
        val scannerBox = view.findViewById<FrameLayout>(R.id.layoutExitScannerBox)
        val previewView = view.findViewById<PreviewView>(R.id.exitCameraPreview)
        val btnScanQr = view.findViewById<Button>(R.id.btnScanExitQr)

        val scanExecutor = Executors.newSingleThreadExecutor()
        var cameraProviderRef: ProcessCameraProvider? = null
        val matched = AtomicBoolean(false)

        val dialog = MaterialAlertDialogBuilder(this)
            .setTitle("Keluar Offline (PIN / QR Guru)")
            .setView(view)
            .setPositiveButton("Verifikasi PIN", null)
            .setNegativeButton("Batal") { d, _ -> d.dismiss() }
            .create()

        fun verifyAndExit(candidate: String) {
            if (RustBridge.nativeVerifyExitInput(sid, candidate, pinHash)) {
                if (matched.compareAndSet(false, true)) {
                    val msg = JSONObject()
                        .put("type", "exited_offline")
                        .put("client_id", clientId)
                        .toString()
                    RustBridge.nativeSendClientMessage(msg)
                    dialog.dismiss()
                    performCleanExit()
                }
            } else {
                tvError.text = "PIN atau QR Keluar tidak cocok dengan sesi ini."
                tvError.visibility = View.VISIBLE
            }
        }

        btnScanQr.setOnClickListener {
            scannerBox.visibility = View.VISIBLE
            btnScanQr.isEnabled = false
            val future = ProcessCameraProvider.getInstance(this)
            future.addListener({
                try {
                    val provider = future.get()
                    cameraProviderRef = provider
                    val preview = Preview.Builder().build().also {
                        it.surfaceProvider = previewView.surfaceProvider
                    }
                    val opts = BarcodeScannerOptions.Builder()
                        .setBarcodeFormats(Barcode.FORMAT_QR_CODE)
                        .build()
                    val mlScanner = BarcodeScanning.getClient(opts)
                    val analysis = ImageAnalysis.Builder()
                        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                        .build()
                    analysis.setAnalyzer(scanExecutor) { proxy ->
                        @OptIn(ExperimentalGetImage::class)
                        val img = proxy.image
                        if (img == null || matched.get()) {
                            proxy.close()
                            return@setAnalyzer
                        }
                        val input = InputImage.fromMediaImage(img, proxy.imageInfo.rotationDegrees)
                        mlScanner.process(input)
                            .addOnSuccessListener { list ->
                                val raw = list.firstOrNull { !it.rawValue.isNullOrBlank() }?.rawValue
                                if (!raw.isNullOrBlank()) {
                                    runOnUiThread { verifyAndExit(raw) }
                                }
                            }
                            .addOnCompleteListener { proxy.close() }
                    }
                    provider.unbindAll()
                    provider.bindToLifecycle(this, CameraSelector.DEFAULT_BACK_CAMERA, preview, analysis)
                } catch (e: Exception) {
                    tvError.text = "Kamera gagal dibuka: ${e.message}"
                    tvError.visibility = View.VISIBLE
                }
            }, ContextCompat.getMainExecutor(this))
        }

        dialog.setOnDismissListener {
            cameraProviderRef?.unbindAll()
            scanExecutor.shutdown()
            if (!exitAllowed) {
                suppressViolationWatch = false
            }
        }

        dialog.show()
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
            verifyAndExit(etPin.text?.toString().orEmpty())
        }
    }

    private fun showStandaloneConfirmDialog() {
        suppressViolationWatch = true
        val view = LayoutInflater.from(this).inflate(R.layout.dialog_standalone_confirm, null)
        val cb = view.findViewById<CheckBox>(R.id.cbConfirmEarlyExit)

        var movingToSummary = false
        val dialog = MaterialAlertDialogBuilder(this)
            .setTitle("Konfirmasi Keluar")
            .setView(view)
            .setPositiveButton("Lanjut Keluar", null)
            .setNegativeButton("Kembali ke Soal") { d, _ -> d.dismiss() }
            .create()

        dialog.setOnDismissListener {
            if (!movingToSummary && !exitAllowed) {
                suppressViolationWatch = false
            }
        }
        dialog.show()

        val posBtn = dialog.getButton(AlertDialog.BUTTON_POSITIVE)
        posBtn.isEnabled = false
        cb.setOnCheckedChangeListener { _, checked ->
            posBtn.isEnabled = checked
        }
        posBtn.setOnClickListener {
            movingToSummary = true
            dialog.dismiss()
            showSummaryCardAndExit(completed = false)
        }
    }

    private fun showSummaryCardAndExit(completed: Boolean) {
        suppressViolationWatch = true
        val elapsedSec = ((SystemClock.elapsedRealtime() - startedAtElapsedMs) / 1000).coerceAtLeast(1)
        val mins = elapsedSec / 60
        val secs = elapsedSec % 60
        val view = LayoutInflater.from(this).inflate(R.layout.dialog_summary_card, null)
        val banner = view.findViewById<LinearLayout>(R.id.layoutSummaryBanner)
        val tvHeading = view.findViewById<TextView>(R.id.tvSummaryHeading)
        val tvDetail = view.findViewById<TextView>(R.id.tvSummaryDetail)

        if (completed && violationCount == 0) {
            banner.setBackgroundColor(ContextCompat.getColor(this, R.color.success_emerald))
            tvHeading.text = "TUNTAS DAN BERSIH (0 PELANGGARAN)"
        } else if (completed) {
            banner.setBackgroundColor(ContextCompat.getColor(this, R.color.warning_amber))
            tvHeading.text = "SELESAI DENGAN CATATAN PELANGGARAN"
        } else {
            banner.setBackgroundColor(ContextCompat.getColor(this, R.color.danger_red))
            tvHeading.text = "KELUAR SEBELUM TUNTAS TERDETEKSI"
        }

        val statusStr = if (completed) "Terkirim / Selesai" else "Keluar Manual"
        tvDetail.text =
            "Nama: $studentName\nNo. Absen: $studentAbsen\nStatus: $statusStr\nDurasi: ${mins}m ${secs}d\nPelanggaran: ${violationCount}x"

        MaterialAlertDialogBuilder(this)
            .setView(view)
            .setCancelable(false)
            .setPositiveButton("Tutup Sesi") { _, _ -> performCleanExit() }
            .show()
    }

    // -----------------------------------------------------------------------
    // Smart Kiosk Violations & Clean Exit (Zero Xiaomi Lock-Screen Reset!)
    // -----------------------------------------------------------------------

    private fun triggerViolation(reason: String) {
        violationCount++
        AlarmForegroundService.start(this, reason)

        binding.tvAlarmMessage.text =
            "PELANGGARAN #${violationCount}: $reason. Kembali ke lembar ujian!"
        binding.layoutAlarmBanner.visibility = View.VISIBLE

        if (mode == ExamExtras.MODE_MANAGED) {
            val msg = JSONObject()
                .put("type", "violation")
                .put("client_id", clientId)
                .put("reason", reason)
                .put("count", violationCount)
                .toString()
            RustBridge.nativeSendClientMessage(msg)
        }
    }

    private fun updateHeaderStatus() {
        if (mode == ExamExtras.MODE_MANAGED) {
            val net = if (lanConnected) "Terhubung Guru ($sid)" else "Offline QR/PIN ($sid)"
            val sub = if (formSubmitted) " | Selesai" else ""
            binding.tvExamConnectionStatus.text = "$net$sub"
            binding.btnExamExit.text = if (formSubmitted) "Selesai" else "Izin Keluar"
        } else {
            binding.tvExamConnectionStatus.text =
                if (formSubmitted) "Mode Mandiri | Selesai Terkirim" else "Mode Mandiri | Terkunci"
            binding.btnExamExit.text =
                if (formSubmitted) "Selesai & Keluar" else "Keluar"
        }
        val btnColor = if (formSubmitted) R.color.success_emerald else R.color.accent_terracotta
        binding.btnExamExit.backgroundTintList = ContextCompat.getColorStateList(this, btnColor)
    }

    private fun applyImmersiveMode() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.insetsController?.let { ctrl ->
                ctrl.hide(WindowInsets.Type.navigationBars())
                ctrl.systemBarsBehavior =
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            }
        }
    }

    private fun performCleanExit() {
        exitAllowed = true
        suppressViolationWatch = true
        AlarmForegroundService.stop(this)
        RustBridge.nativeStopSessionClient()
        CookieManager.getInstance().flush()

        val intent = Intent(this, EntryActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK
        }
        startActivity(intent)
        finish()
    }
}
