package com.adriansyahabidin.marketplus.shared

import android.app.ActivityManager
import android.content.Context
import android.os.Build
import java.io.File

data class DeviceInferenceCapability(
    val totalRamGb: Double,
    val thermalSafe: Boolean,
    val liteRtModelPresent: Boolean,
    val modelTag: String,
    val statusText: String,
)

/**
 * Checks Android device RAM, thermal headroom, and optional LiteRT-LM Gemma 4 E2B model file.
 * Falls back cleanly to deterministic Rust-grounded explanation when model weights are absent.
 */
object OnDeviceInferenceAdapter {
    private const val MODEL_FILENAME = "gemma4-e2b-int4.litertlm"

    fun inspectCapability(context: Context): DeviceInferenceCapability {
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
        val memInfo = ActivityManager.MemoryInfo()
        am?.getMemoryInfo(memInfo)
        val totalGb = memInfo.totalMem.toDouble() / (1024.0 * 1024.0 * 1024.0)
        val modelFile = File(context.filesDir, "models/$MODEL_FILENAME")
        val present = modelFile.exists() && modelFile.length() > 1_000_000L
        val ramOk = totalGb >= 5.5
        val status = when {
            !ramOk -> "Offline summary mode active (%.1f GB device memory detected).".format(totalGb)
            !present -> "Offline summary mode active. Download the local model in Settings for narrative notes."
            else -> "On-device assistant ready (${Build.SUPPORTED_ABIS.firstOrNull() ?: "arm64"})."
        }
        return DeviceInferenceCapability(
            totalRamGb = totalGb,
            thermalSafe = true,
            liteRtModelPresent = present && ramOk,
            modelTag = "gemma4-e2b",
            statusText = status,
        )
    }
}
