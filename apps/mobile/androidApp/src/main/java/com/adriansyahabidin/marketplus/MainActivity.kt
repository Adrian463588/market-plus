package com.adriansyahabidin.marketplus

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.*
import androidx.lifecycle.lifecycleScope
import com.adriansyahabidin.marketplus.shared.*
import com.adriansyahabidin.marketplus.ui.MarketPlusMobileApp
import com.adriansyahabidin.marketplus.ui.MarketPlusTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.market_plus_ffi.MobileEngine
import java.io.File

class MainActivity : ComponentActivity() {
    private var rustEngine: MobileEngine? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val dbPath = File(filesDir, "market_plus_mobile.sqlite").absolutePath
        val cap = OnDeviceInferenceAdapter.inspectCapability(this)

        setContent {
            var state by remember {
                mutableStateOf(
                    MobileUiState(
                        deviceRamGb = cap.totalRamGb,
                        liteRtReady = cap.liteRtModelPresent,
                        statusMessage = cap.statusText
                    )
                )
            }

            LaunchedEffect(Unit) {
                withContext(Dispatchers.IO) {
                    try {
                        val eng = MobileEngine.open(dbPath)
                        rustEngine = eng
                        val insts = eng.listInstruments().map {
                            MobileInstrument(
                                canonicalKey = it.canonicalKey,
                                venue = it.venue,
                                symbol = it.symbol,
                                assetClass = it.assetClass,
                                quoteCurrency = it.quoteCurrency,
                                name = it.name,
                                timezone = it.timezone
                            )
                        }
                        val cachedBars = eng.getBars(state.selectedKey, state.interval, 200u).map {
                            MobileBar(it.openTs, it.closeTs, it.open, it.high, it.low, it.close, it.volume, it.volumeKind, it.providerId)
                        }
                        val port = eng.paperPortfolioJson()
                        withContext(Dispatchers.Main) {
                            state = state.copy(
                                instruments = insts,
                                bars = cachedBars,
                                portfolioJson = port
                            )
                        }
                    } catch (t: Throwable) {
                        withContext(Dispatchers.Main) {
                            state = state.copy(errorMessage = "Unable to open local workspace: ${t.message}")
                        }
                    }
                }
            }

            MarketPlusTheme(darkTheme = state.darkTheme) {
                MarketPlusMobileApp(
                    state = state,
                    onSelectTab = { state = state.copy(tab = it) },
                    onSelectSymbol = { key ->
                        state = state.copy(selectedKey = key)
                        lifecycleScope.launch(Dispatchers.IO) {
                            val eng = rustEngine ?: return@launch
                            val b = eng.getBars(key, state.interval, 200u).map {
                                MobileBar(it.openTs, it.closeTs, it.open, it.high, it.low, it.close, it.volume, it.volumeKind, it.providerId)
                            }
                            withContext(Dispatchers.Main) {
                                state = state.copy(bars = b)
                            }
                        }
                    },
                    onRefreshFeed = {
                        state = state.copy(loading = true, errorMessage = null)
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val fetched = eng.refreshBars(state.selectedKey, state.interval, 120u).map {
                                    MobileBar(it.openTs, it.closeTs, it.open, it.high, it.low, it.close, it.volume, it.volumeKind, it.providerId)
                                }
                                val sig = runCatching { eng.evaluateSignal(state.selectedKey, state.interval) }.getOrNull()
                                withContext(Dispatchers.Main) {
                                    state = state.copy(
                                        loading = false,
                                        bars = fetched,
                                        signal = sig?.let {
                                            MobileSignal(it.instrumentKey, it.direction, it.score, it.strategyVersion, it.invalidationPrice, it.freshness, it.reason)
                                        },
                                        statusMessage = "Updated · ${fetched.size} price bars loaded"
                                    )
                                }
                            } catch (t: Throwable) {
                                withContext(Dispatchers.Main) {
                                    state = state.copy(loading = false, errorMessage = t.message)
                                }
                            }
                        }
                    },
                    onExplainAi = {
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val exp = eng.explainGrounded(state.selectedKey, state.interval, "trend signal", state.locale.name.lowercase())
                                withContext(Dispatchers.Main) {
                                    state = state.copy(
                                        explanation = MobileExplanation(
                                            asOf = exp.asOf,
                                            thesis = exp.thesis,
                                            evidenceIds = exp.evidenceIds,
                                            risks = exp.risks,
                                            abstain = exp.abstain,
                                            runtimeMode = if (state.liteRtReady) "On-device model" else "Offline summary"
                                        )
                                    )
                                }
                            } catch (t: Throwable) {
                                withContext(Dispatchers.Main) {
                                    state = state.copy(errorMessage = t.message)
                                }
                            }
                        }
                    },
                    onSubmitPaperBuy = {
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val px = state.bars.lastOrNull()?.close?.toString() ?: "44000"
                                val qty = if (state.selectedKey.startsWith("IDX:")) "100" else "0.01"
                                eng.submitPaperOrder("mob-${System.currentTimeMillis()}", state.selectedKey, "buy", qty, px)
                                val port = eng.paperPortfolioJson()
                                withContext(Dispatchers.Main) {
                                    state = state.copy(portfolioJson = port, statusMessage = "Paper order recorded.")
                                }
                            } catch (t: Throwable) {
                                withContext(Dispatchers.Main) {
                                    state = state.copy(errorMessage = t.message)
                                }
                            }
                        }
                    },
                    onToggleKillSwitch = { active ->
                        lifecycleScope.launch(Dispatchers.IO) {
                            val eng = rustEngine ?: return@launch
                            val res = eng.toggleKillSwitch(active)
                            val port = eng.paperPortfolioJson()
                            withContext(Dispatchers.Main) {
                                state = state.copy(killSwitchActive = res, portfolioJson = port)
                            }
                        }
                    },
                    onToggleTheme = { state = state.copy(darkTheme = !state.darkTheme) },
                    onToggleLocale = {
                        val next = if (state.locale == AppLocale.EN) AppLocale.ID else AppLocale.EN
                        state = state.copy(locale = next)
                    },
                    onExportEncrypted = { pass ->
                        runCatching { rustEngine?.exportEncryptedBundleJson(pass) ?: "{}" }
                            .getOrElse { "{\"error\":\"${it.message}\"}" }
                    }
                )
            }
        }
    }
}
