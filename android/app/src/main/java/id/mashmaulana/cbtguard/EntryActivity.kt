package id.mashmaulana.cbtguard

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.text.SpannableString
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.view.View
import android.view.inputmethod.EditorInfo
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.OptIn
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.widget.TooltipCompat
import androidx.camera.core.Camera
import androidx.camera.core.CameraSelector
import androidx.camera.core.ExperimentalGetImage
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.TorchState
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.core.content.ContextCompat
import com.google.mlkit.vision.barcode.BarcodeScannerOptions
import com.google.mlkit.vision.barcode.BarcodeScanning
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.common.InputImage
import com.google.zxing.BinaryBitmap
import com.google.zxing.MultiFormatReader
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import id.mashmaulana.cbtguard.databinding.ActivityEntryBinding
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

class EntryActivity : AppCompatActivity() {

    private lateinit var binding: ActivityEntryBinding
    private lateinit var cameraExecutor: ExecutorService
    private val scanHandled = AtomicBoolean(false)
    private val zxingReader = MultiFormatReader()

    private var cameraProvider: ProcessCameraProvider? = null
    private var activeCamera: Camera? = null
    private var isCameraEnabled: Boolean = true
    private var torchEnabled: Boolean = false

    private val cameraPermLauncher = registerForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions()
    ) { results ->
        val camGranted = results[Manifest.permission.CAMERA] == true ||
            ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
        if (camGranted) {
            binding.layoutCameraPermission.visibility = View.GONE
            updateScannerControlsUi()
            if (isCameraEnabled) {
                startCamera()
            }
        } else {
            binding.layoutCameraPermission.visibility = View.VISIBLE
            updateScannerControlsUi()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        AlarmForegroundService.stop(this)
        binding = ActivityEntryBinding.inflate(layoutInflater)
        setContentView(binding.root)

        val brand = SpannableString("eXambat")
        brand.setSpan(
            ForegroundColorSpan(ContextCompat.getColor(this, R.color.accent_terracotta)),
            1,
            2,
            Spanned.SPAN_EXCLUSIVE_EXCLUSIVE
        )
        binding.tvEntryBrand.text = brand

        cameraExecutor = Executors.newSingleThreadExecutor()

        binding.btnGoogleAccount.setOnClickListener {
            startActivity(Intent(this, GoogleLoginActivity::class.java))
        }

        binding.btnToggleCamera.setOnClickListener {
            toggleCamera()
        }

        binding.btnResumeCamera.setOnClickListener {
            if (!isCameraEnabled) {
                toggleCamera()
            }
        }

        binding.btnToggleTorch.setOnClickListener {
            if (!isCameraEnabled) return@setOnClickListener
            val cam = activeCamera ?: return@setOnClickListener
            if (cam.cameraInfo.hasFlashUnit()) {
                torchEnabled = !torchEnabled
                cam.cameraControl.enableTorch(torchEnabled)
                updateScannerControlsUi()
            }
        }

        binding.btnGrantCamera.setOnClickListener {
            requestInitialPermissions()
        }

        binding.btnManualContinue.setOnClickListener {
            submitInput(binding.etManualUrl.text?.toString().orEmpty())
        }

        binding.etManualUrl.setOnEditorActionListener { _, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_GO || actionId == EditorInfo.IME_ACTION_DONE) {
                submitInput(binding.etManualUrl.text?.toString().orEmpty())
                true
            } else {
                false
            }
        }

        refreshGoogleAccountCard()
        updateScannerControlsUi()
        checkAndStartCamera()
    }

    override fun onResume() {
        super.onResume()
        scanHandled.set(false)
        if (torchEnabled && activeCamera?.cameraInfo?.torchState?.value != TorchState.ON) {
            torchEnabled = false
        }
        refreshGoogleAccountCard()
        updateScannerControlsUi()
    }

    override fun onDestroy() {
        super.onDestroy()
        cameraExecutor.shutdown()
    }

    private fun toggleCamera() {
        if (isCameraEnabled) {
            isCameraEnabled = false
            stopCamera()
            updateScannerControlsUi()
        } else {
            isCameraEnabled = true
            scanHandled.set(false)
            updateScannerControlsUi()
            checkAndStartCamera()
        }
    }

    private fun stopCamera() {
        if (torchEnabled) {
            try {
                activeCamera?.cameraControl?.enableTorch(false)
            } catch (_: Exception) {
            }
            torchEnabled = false
        }
        try {
            cameraProvider?.unbindAll()
        } catch (_: Exception) {
        }
        activeCamera = null
    }

    private fun updateScannerControlsUi() {
        val camLabel = if (isCameraEnabled) {
            getString(R.string.scanner_turn_off_camera)
        } else {
            getString(R.string.scanner_turn_on_camera)
        }
        binding.btnToggleCamera.setImageResource(
            if (isCameraEnabled) R.drawable.ic_camera_on else R.drawable.ic_camera_off
        )
        binding.btnToggleCamera.setBackgroundResource(
            if (isCameraEnabled) R.drawable.bg_circle_btn_dark else R.drawable.bg_circle_btn_active
        )
        binding.btnToggleCamera.contentDescription = camLabel
        TooltipCompat.setTooltipText(binding.btnToggleCamera, camLabel)

        val hasPermBlock = binding.layoutCameraPermission.visibility == View.VISIBLE
        if (isCameraEnabled) {
            binding.layoutCameraPaused.visibility = View.GONE
            binding.cameraPreview.visibility = if (hasPermBlock) View.INVISIBLE else View.VISIBLE
            binding.viewfinderOverlay.visibility = if (hasPermBlock) View.GONE else View.VISIBLE
            binding.tvScannerHint.visibility = if (hasPermBlock) View.GONE else View.VISIBLE
        } else {
            binding.layoutCameraPaused.visibility = if (hasPermBlock) View.GONE else View.VISIBLE
            binding.cameraPreview.visibility = View.INVISIBLE
            binding.viewfinderOverlay.visibility = View.GONE
            binding.tvScannerHint.visibility = View.GONE
        }

        val canUseTorch = isCameraEnabled && !hasPermBlock && (activeCamera?.cameraInfo?.hasFlashUnit() == true)
        if (!canUseTorch) {
            torchEnabled = false
        }
        val torchLabel = if (torchEnabled) {
            getString(R.string.scanner_turn_off_torch)
        } else {
            getString(R.string.scanner_turn_on_torch)
        }
        binding.btnToggleTorch.isEnabled = canUseTorch
        binding.btnToggleTorch.alpha = if (canUseTorch) 1.0f else 0.42f
        binding.btnToggleTorch.setImageResource(
            if (torchEnabled) R.drawable.ic_torch_on else R.drawable.ic_torch_off
        )
        binding.btnToggleTorch.setBackgroundResource(
            if (torchEnabled) R.drawable.bg_circle_btn_active else R.drawable.bg_circle_btn_dark
        )
        binding.btnToggleTorch.contentDescription = torchLabel
        TooltipCompat.setTooltipText(binding.btnToggleTorch, torchLabel)
    }

    private fun refreshGoogleAccountCard() {
        val signedIn = WebViewSecurityHelper.isGoogleSignedIn(this)
        if (signedIn) {
            binding.tvGoogleAuthTitle.text = "Akun Google Tersimpan"
            binding.tvGoogleAuthStatus.text = "Siap membuka Google Form tanpa login ulang"
            binding.btnGoogleAccount.text = "Kelola"
            binding.btnGoogleAccount.backgroundTintList =
                ContextCompat.getColorStateList(this, R.color.success_emerald)
        } else {
            binding.tvGoogleAuthTitle.text = "Akun Google Belum Login"
            binding.tvGoogleAuthStatus.text = "Disarankan login 1 kali sebelum mulai ujian"
            binding.btnGoogleAccount.text = "Login"
            binding.btnGoogleAccount.backgroundTintList =
                ContextCompat.getColorStateList(this, R.color.accent_terracotta)
        }
    }

    private fun checkAndStartCamera() {
        val camGranted = ContextCompat.checkSelfPermission(
            this,
            Manifest.permission.CAMERA
        ) == PackageManager.PERMISSION_GRANTED
        val notifNeeded = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS
            ) != PackageManager.PERMISSION_GRANTED

        if (camGranted) {
            binding.layoutCameraPermission.visibility = View.GONE
            updateScannerControlsUi()
            if (isCameraEnabled) {
                startCamera()
            }
            if (notifNeeded) {
                cameraPermLauncher.launch(arrayOf(Manifest.permission.POST_NOTIFICATIONS))
            }
        } else {
            binding.layoutCameraPermission.visibility = View.VISIBLE
            updateScannerControlsUi()
            requestInitialPermissions()
        }
    }

    private fun requestInitialPermissions() {
        val perms = mutableListOf(Manifest.permission.CAMERA)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            perms.add(Manifest.permission.POST_NOTIFICATIONS)
        }
        cameraPermLauncher.launch(perms.toTypedArray())
    }

    private fun startCamera() {
        val providerFuture = ProcessCameraProvider.getInstance(this)
        providerFuture.addListener({
            val provider = providerFuture.get()
            cameraProvider = provider
            if (!isCameraEnabled) {
                provider.unbindAll()
                return@addListener
            }

            val preview = Preview.Builder().build().also {
                it.surfaceProvider = binding.cameraPreview.surfaceProvider
            }

            val options = BarcodeScannerOptions.Builder()
                .setBarcodeFormats(Barcode.FORMAT_QR_CODE)
                .build()
            val mlKitScanner = BarcodeScanning.getClient(options)

            val analysis = ImageAnalysis.Builder()
                .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                .build()
                .also { imageAnalysis ->
                    imageAnalysis.setAnalyzer(cameraExecutor) { proxy ->
                        analyzeFrame(proxy, mlKitScanner)
                    }
                }

            try {
                provider.unbindAll()
                activeCamera = provider.bindToLifecycle(
                    this,
                    CameraSelector.DEFAULT_BACK_CAMERA,
                    preview,
                    analysis
                )
                if (torchEnabled && activeCamera?.cameraInfo?.hasFlashUnit() == true) {
                    activeCamera?.cameraControl?.enableTorch(true)
                }
                updateScannerControlsUi()
            } catch (e: Exception) {
                showError("Kamera tidak dapat dibuka: ${e.message}")
            }
        }, ContextCompat.getMainExecutor(this))
    }

    @OptIn(ExperimentalGetImage::class)
    private fun analyzeFrame(
        imageProxy: ImageProxy,
        scanner: com.google.mlkit.vision.barcode.BarcodeScanner
    ) {
        if (!isCameraEnabled || scanHandled.get()) {
            imageProxy.close()
            return
        }

        val zxingHit = tryDecodeZxing(imageProxy)
        if (!zxingHit.isNullOrBlank()) {
            imageProxy.close()
            onQrDetected(zxingHit)
            return
        }

        val mediaImage = imageProxy.image
        if (mediaImage == null) {
            imageProxy.close()
            return
        }

        val inputImage = InputImage.fromMediaImage(mediaImage, imageProxy.imageInfo.rotationDegrees)
        scanner.process(inputImage)
            .addOnSuccessListener { barcodes ->
                val raw = barcodes.firstOrNull { !it.rawValue.isNullOrBlank() }?.rawValue
                if (!raw.isNullOrBlank()) {
                    onQrDetected(raw)
                }
            }
            .addOnCompleteListener {
                imageProxy.close()
            }
    }

    private fun tryDecodeZxing(imageProxy: ImageProxy): String? {
        return try {
            val plane = imageProxy.planes.firstOrNull() ?: return null
            val buffer = plane.buffer
            val data = ByteArray(buffer.remaining())
            buffer.get(data)
            buffer.rewind()
            val source = PlanarYUVLuminanceSource(
                data,
                imageProxy.width,
                imageProxy.height,
                0,
                0,
                imageProxy.width,
                imageProxy.height,
                false
            )
            val bitmap = BinaryBitmap(HybridBinarizer(source))
            zxingReader.decode(bitmap).text
        } catch (_: Exception) {
            null
        } finally {
            zxingReader.reset()
        }
    }

    private fun onQrDetected(rawValue: String) {
        if (!isCameraEnabled || !scanHandled.compareAndSet(false, true)) return
        runOnUiThread {
            submitInput(rawValue, fromScanner = true)
        }
    }

    private fun submitInput(rawInput: String, fromScanner: Boolean = false) {
        hideError()
        val parsed = RustBridge.parseLaunchInput(rawInput)
        parsed.onSuccess { target ->
            val intent = Intent(this, IdentityActivity::class.java).apply {
                when (target) {
                    is LaunchTarget.Managed -> {
                        putExtra(ExamExtras.MODE, ExamExtras.MODE_MANAGED)
                        putExtra(ExamExtras.SID, target.sid)
                        putExtra(ExamExtras.TITLE, target.title)
                        putExtra(ExamExtras.URL, target.url)
                        putExtra(ExamExtras.WS_URL, target.ws)
                        putExtra(ExamExtras.PIN_HASH, target.pinHash)
                    }
                    is LaunchTarget.Standalone -> {
                        putExtra(ExamExtras.MODE, ExamExtras.MODE_STANDALONE)
                        putExtra(ExamExtras.TITLE, "Tugas Mode Mandiri")
                        putExtra(ExamExtras.URL, target.url)
                    }
                }
            }
            startActivity(intent)
        }.onFailure { err ->
            showError(err.message ?: "Tautan atau QR tidak valid.")
            if (fromScanner) {
                binding.cameraPreview.postDelayed({ scanHandled.set(false) }, 1400)
            }
        }
    }

    private fun showError(msg: String) {
        binding.tvEntryError.text = msg
        binding.tvEntryError.visibility = View.VISIBLE
    }

    private fun hideError() {
        binding.tvEntryError.visibility = View.GONE
    }
}
