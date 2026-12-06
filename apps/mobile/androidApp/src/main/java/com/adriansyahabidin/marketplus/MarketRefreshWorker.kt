package com.adriansyahabidin.marketplus

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.market_plus_ffi.MobileEngine
import java.io.File
import java.security.KeyStore
import java.util.concurrent.TimeUnit
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

object AndroidKeystoreSecrets {
    private const val PREF_NAME = "market_plus_keystore_prefs"
    private const val KEY_ALIAS = "market_plus_provider_aes"
    private val KNOWN_KEYS = listOf(
        "idx_licensed_api_key",
        "twelvedata_api_key",
        "oanda_v20_api_key",
        "coingecko_api_key"
    )

    private fun getOrCreateKey(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getKey(KEY_ALIAS, null) as? SecretKey)?.let { return it }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(
            KeyGenParameterSpec.Builder(
                KEY_ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .build()
        )
        return gen.generateKey()
    }

    fun saveSecret(context: Context, keyName: String, rawValue: String) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, getOrCreateKey())
        val ct = cipher.doFinal(rawValue.toByteArray(Charsets.UTF_8))
        val ivB64 = Base64.encodeToString(cipher.iv, Base64.NO_WRAP)
        val ctB64 = Base64.encodeToString(ct, Base64.NO_WRAP)
        context.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
            .edit()
            .putString("${keyName}_iv", ivB64)
            .putString("${keyName}_ct", ctB64)
            .apply()
    }

    fun loadIntoEngine(context: Context, eng: MobileEngine) {
        val prefs = context.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
        for (k in KNOWN_KEYS) {
            val ivB64 = prefs.getString("${k}_iv", null) ?: continue
            val ctB64 = prefs.getString("${k}_ct", null) ?: continue
            runCatching {
                val iv = Base64.decode(ivB64, Base64.NO_WRAP)
                val ct = Base64.decode(ctB64, Base64.NO_WRAP)
                val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                cipher.init(Cipher.DECRYPT_MODE, getOrCreateKey(), GCMParameterSpec(128, iv))
                val plain = String(cipher.doFinal(ct), Charsets.UTF_8)
                if (plain.isNotBlank()) {
                    eng.setProviderCredential(k, plain)
                }
            }
        }
    }
}

class MarketRefreshWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {
    override suspend fun doWork(): Result = withContext(Dispatchers.IO) {
        val dbPath = File(applicationContext.filesDir, "market_plus_mobile.sqlite").absolutePath
        runCatching {
            val eng = MobileEngine.open(dbPath)
            AndroidKeystoreSecrets.loadIntoEngine(applicationContext, eng)
            val watchlist = runCatching { eng.listWatchlist() }.getOrDefault(emptyList())
            val keys = (watchlist + listOf(
                "IDX:BBCA:equity:IDR",
                "BINANCE:LTCUSDT:crypto:USDT",
                "BINANCE:BNBUSDT:crypto:USDT",
                "FX_REF:USDJPY:fx:JPY"
            )).distinct().take(6)

            for (key in keys) {
                val interval = if (key.contains(":fx:")) "5m" else "1d"
                runCatching { eng.refreshBars(key, interval, 60u) }
            }
            runCatching { eng.evaluateJournalJson(120u) }
            Result.success()
        }.getOrElse {
            Result.retry()
        }
    }

    companion object {
        private const val UNIQUE_WORK_NAME = "marketplus_periodic_refresh"

        fun schedulePeriodicRefresh(context: Context, enabled: Boolean) {
            val wm = WorkManager.getInstance(context)
            if (!enabled) {
                wm.cancelUniqueWork(UNIQUE_WORK_NAME)
                return
            }
            val constraints = Constraints.Builder()
                .setRequiredNetworkType(NetworkType.CONNECTED)
                .setRequiresBatteryNotLow(true)
                .build()
            val request = PeriodicWorkRequestBuilder<MarketRefreshWorker>(15, TimeUnit.MINUTES)
                .setConstraints(constraints)
                .build()
            wm.enqueueUniquePeriodicWork(
                UNIQUE_WORK_NAME,
                ExistingPeriodicWorkPolicy.UPDATE,
                request,
            )
        }
    }
}
