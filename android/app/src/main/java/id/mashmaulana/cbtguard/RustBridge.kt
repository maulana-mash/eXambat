package id.mashmaulana.cbtguard

import org.json.JSONObject

interface RustEventListener {
    fun onRustEvent(eventJson: String)
}

sealed class LaunchTarget {
    data class Managed(
        val sid: String,
        val title: String,
        val url: String,
        val ws: String,
        val pinHash: String,
    ) : LaunchTarget()

    data class Standalone(
        val url: String,
    ) : LaunchTarget()
}

object RustBridge {
    init {
        System.loadLibrary("cbt_android_jni")
    }

    @JvmStatic
    external fun nativeParseLaunchInput(raw: String): String

    @JvmStatic
    external fun nativeVerifyExitInput(sid: String, rawInput: String, expectedHash: String): Boolean

    @JvmStatic
    external fun nativeIsFormSubmitted(url: String): Boolean

    @JvmStatic
    external fun nativeIsNavigationAllowed(targetUrl: String, examRootUrl: String): Boolean

    @JvmStatic
    external fun nativeStartSessionClient(
        wsUrl: String,
        sid: String,
        clientId: String,
        name: String,
        absen: String,
        callback: RustEventListener,
    )

    @JvmStatic
    external fun nativeSendClientMessage(jsonMsg: String): Boolean

    @JvmStatic
    external fun nativeStopSessionClient()

    fun parseLaunchInput(raw: String): Result<LaunchTarget> {
        return try {
            val jsonStr = nativeParseLaunchInput(raw)
            val obj = JSONObject(jsonStr)
            if (!obj.optBoolean("ok", false)) {
                return Result.failure(
                    IllegalArgumentException(obj.optString("error", "Input tidak valid."))
                )
            }
            val data = obj.getJSONObject("data")
            when (data.optString("mode")) {
                "managed" -> {
                    val sid = data.optString("sid")
                    val url = data.optString("url")
                    val ws = data.optString("ws")
                    val pinHash = data.optString("pinHash")
                        .ifBlank { data.optString("pin_hash") }
                    if (sid.isBlank() || url.isBlank() || pinHash.isBlank()) {
                        return Result.failure(
                            IllegalArgumentException("Data QR sesi eXambat tidak lengkap.")
                        )
                    }
                    Result.success(
                        LaunchTarget.Managed(
                            sid = sid,
                            title = data.optString("title", "Sesi Ujian eXambat"),
                            url = url,
                            ws = ws,
                            pinHash = pinHash,
                        )
                    )
                }
                "standalone" -> {
                    val url = data.optString("url")
                    if (url.isBlank()) {
                        return Result.failure(IllegalArgumentException("Tautan web kosong."))
                    }
                    Result.success(LaunchTarget.Standalone(url = url))
                }
                else -> Result.failure(IllegalArgumentException("Mode QR tidak dikenali."))
            }
        } catch (e: Exception) {
            Result.failure(
                IllegalArgumentException("Gagal memproses QR atau tautan: ${e.message}")
            )
        }
    }
}
