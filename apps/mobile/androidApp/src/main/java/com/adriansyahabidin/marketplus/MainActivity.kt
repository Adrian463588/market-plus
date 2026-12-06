package com.adriansyahabidin.marketplus

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.lifecycle.lifecycleScope
import com.adriansyahabidin.marketplus.shared.*
import com.adriansyahabidin.marketplus.ui.MarketPlusMobileApp
import com.adriansyahabidin.marketplus.ui.MarketPlusTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import uniffi.market_plus_ffi.MobileEngine
import java.io.File

class MainActivity : ComponentActivity() {
    private var rustEngine: MobileEngine? = null

    private fun parseDoubleArray(obj: JSONObject, key: String): List<Double?> {
        val arr = obj.optJSONArray(key) ?: return emptyList()
        return List(arr.length()) { idx -> if (arr.isNull(idx)) null else arr.optDouble(idx) }
    }

    private data class ChartOverlayBundle(
        val ma7: List<Double?>,
        val ma30: List<Double?>,
        val ma50: List<Double?>,
        val patterns: List<MobilePatternMarker>,
    )

    private fun loadChartOverlays(eng: MobileEngine, key: String, interval: String): ChartOverlayBundle {
        val indJson = runCatching { JSONObject(eng.calculateIndicatorsJson(key, interval)) }.getOrNull()
        val ma7 = indJson?.let { parseDoubleArray(it, "sma7") } ?: emptyList()
        val ma30 = indJson?.let { parseDoubleArray(it, "sma30") } ?: emptyList()
        val ma50 = indJson?.let { parseDoubleArray(it, "sma50") } ?: emptyList()

        val patsArr = runCatching {
            org.json.JSONArray(eng.detectPatternsJson(key, interval)).optJSONArray(0)
        }.getOrNull()
        val patterns = buildList {
            if (patsArr != null) {
                for (i in 0 until patsArr.length()) {
                    val o = patsArr.optJSONObject(i) ?: continue
                    val sig = if (o.isNull("signal_marker")) null else o.optString("signal_marker")
                    val idx = if (o.isNull("marker_index")) o.optInt("detected_at_index") else o.optInt("marker_index")
                    val chArr = o.optJSONArray("channel_points")
                    val chPts = buildList {
                        if (chArr != null) {
                            for (k in 0 until chArr.length()) {
                                val pair = chArr.optJSONArray(k) ?: continue
                                if (pair.length() >= 2) {
                                    add(pair.optInt(0) to pair.optDouble(1))
                                }
                            }
                        }
                    }
                    add(
                        MobilePatternMarker(
                            barIndex = idx,
                            name = o.optString("name"),
                            signal = sig,
                            category = o.optString("category", ""),
                            channelPoints = chPts,
                        )
                    )
                }
            }
        }
        return ChartOverlayBundle(ma7, ma30, ma50, patterns)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val dbPath = File(filesDir, "market_plus_mobile.sqlite").absolutePath
        val cap = OnDeviceInferenceAdapter.inspectCapability(this)

        setContent {
            var savedTabName by rememberSaveable { mutableStateOf(MobileNavTab.Markets.name) }
            var savedKey by rememberSaveable { mutableStateOf("BINANCE:BTCUSDT:crypto:USDT") }
            var savedDark by rememberSaveable { mutableStateOf(false) }
            var savedLocaleName by rememberSaveable { mutableStateOf(AppLocale.EN.name) }

            var state by remember {
                mutableStateOf(
                    MobileUiState(
                        tab = MobileNavTab.valueOf(savedTabName),
                        selectedKey = savedKey,
                        darkTheme = savedDark,
                        locale = AppLocale.valueOf(savedLocaleName),
                        deviceRamGb = cap.totalRamGb,
                        liteRtReady = cap.liteRtModelPresent,
                        statusMessage = cap.statusText
                    )
                )
            }

            fun updateState(transform: (MobileUiState) -> MobileUiState) {
                val next = transform(state)
                state = next
                savedTabName = next.tab.name
                savedKey = next.selectedKey
                savedDark = next.darkTheme
                savedLocaleName = next.locale.name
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
                        val overlays = loadChartOverlays(eng, state.selectedKey, state.interval)
                        val port = eng.paperPortfolioJson()
                        withContext(Dispatchers.Main) {
                            state = state.copy(
                                instruments = insts,
                                bars = cachedBars,
                                ma7 = overlays.ma7,
                                ma30 = overlays.ma30,
                                ma50 = overlays.ma50,
                                patterns = overlays.patterns,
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
                val triggerRefresh: () -> Unit = {
                    val key = state.selectedKey
                    updateState { it.copy(loading = true, errorMessage = null, errorByKey = it.errorByKey - key) }
                    lifecycleScope.launch(Dispatchers.IO) {
                        try {
                            val eng = rustEngine ?: error("Engine unavailable")
                            val fetched = eng.refreshBars(key, state.interval, 120u).map {
                                MobileBar(it.openTs, it.closeTs, it.open, it.high, it.low, it.close, it.volume, it.volumeKind, it.providerId)
                            }
                            val overlays = loadChartOverlays(eng, key, state.interval)
                            val sig = runCatching { eng.evaluateSignal(key, state.interval) }.getOrNull()
                            val mobSig = sig?.let {
                                MobileSignal(it.instrumentKey, it.direction, it.score, it.strategyVersion, it.invalidationPrice, it.freshness, it.reason)
                            }
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    cur.copy(
                                        loading = false,
                                        bars = fetched,
                                        ma7 = overlays.ma7,
                                        ma30 = overlays.ma30,
                                        ma50 = overlays.ma50,
                                        patterns = overlays.patterns,
                                        signal = mobSig,
                                        signalByKey = if (mobSig != null) cur.signalByKey + (key to mobSig) else cur.signalByKey,
                                        statusMessage = "Updated ${fetched.size} price bars",
                                        statusByKey = cur.statusByKey + (key to "Updated · ${fetched.size} price bars"),
                                        errorByKey = cur.errorByKey - key,
                                    )
                                }
                            }
                        } catch (t: Throwable) {
                            val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    cur.copy(
                                        loading = false,
                                        errorMessage = null,
                                        errorByKey = cur.errorByKey + (key to mapped)
                                    )
                                }
                            }
                        }
                    }
                }

                val triggerLiveAnalysis: (String) -> Unit = { targetKey ->
                    updateState {
                        it.copy(
                            liveBusy = true,
                            selectedKey = targetKey,
                            errorMessage = null,
                            errorByKey = it.errorByKey - targetKey
                        )
                    }
                    lifecycleScope.launch(Dispatchers.IO) {
                        try {
                            val eng = rustEngine ?: error("Engine unavailable")
                            if (targetKey.contains(":equity:")) {
                                val json = JSONObject(eng.analyzeEquityLiveJson(targetKey))
                                val ratios = json.getJSONObject("ratios")
                                val rating = json.getJSONObject("rating")
                                val setup = json.getJSONObject("setup")
                                val tech = setup.getJSONObject("technical")
                                fun optD(obj: JSONObject, key: String): Double? =
                                    if (obj.isNull(key)) null else obj.optDouble(key)
                                val card = LiveEquityCard(
                                    symbol = json.optString("symbol"),
                                    asOfDate = json.optString("as_of_date"),
                                    barsCount = json.optInt("bars_count"),
                                    latestClose = json.optDouble("latest_close"),
                                    latestVolume = json.optDouble("latest_volume"),
                                    rating = rating.optString("rating"),
                                    ratingScore = rating.optDouble("composite_score"),
                                    peRatio = optD(ratios, "pe_ratio"),
                                    pbRatio = optD(ratios, "pb_ratio"),
                                    roePct = optD(ratios, "roe_pct"),
                                    netMarginPct = optD(ratios, "net_margin_pct"),
                                    signal = setup.optString("signal"),
                                    confidence = setup.optDouble("confidence"),
                                    entryLow = setup.optDouble("entry_zone_low"),
                                    entryHigh = setup.optDouble("entry_zone_high"),
                                    stopLoss = setup.optDouble("stop_loss"),
                                    target1 = setup.optDouble("target_1"),
                                    target2 = setup.optDouble("target_2"),
                                    rr1 = setup.optDouble("risk_reward_1"),
                                    rr2 = setup.optDouble("risk_reward_2"),
                                    indicatorsSummary = "SMA20 %.0f · SMA50 %.0f · SMA200 %.0f · RSI14 %.1f · ADX %.1f".format(
                                        tech.optDouble("sma20"),
                                        tech.optDouble("sma50"),
                                        tech.optDouble("sma200"),
                                        tech.optDouble("rsi14"),
                                        tech.optDouble("adx14"),
                                    )
                                )
                                val syncedSignal = MobileSignal(
                                    instrumentKey = targetKey,
                                    direction = card.signal.lowercase(),
                                    score = ((card.confidence * 100.0).toInt()).let {
                                        if (card.signal.equals("Sell", ignoreCase = true)) -it else it
                                    },
                                    strategyVersion = "equity-live",
                                    invalidationPrice = "%,.0f IDR".format(card.stopLoss),
                                    freshness = card.asOfDate,
                                    reason = "${card.symbol} closed at %,.0f IDR with ${card.rating} fundamentals (%.0f/100). Entry %,.0f–%,.0f, TP1 %,.0f.".format(
                                        card.latestClose,
                                        card.ratingScore,
                                        card.entryLow,
                                        card.entryHigh,
                                        card.target1
                                    )
                                )
                                val freshnessText = "Updated ${card.asOfDate} · Yahoo Finance (${card.barsCount} bars)"
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            liveBusy = false,
                                            liveEquity = card,
                                            signal = syncedSignal,
                                            equityByKey = cur.equityByKey + (targetKey to card),
                                            signalByKey = cur.signalByKey + (targetKey to syncedSignal),
                                            statusByKey = cur.statusByKey + (targetKey to freshnessText),
                                            errorByKey = cur.errorByKey - targetKey,
                                            errorMessage = null,
                                            statusMessage = freshnessText
                                        )
                                    }
                                }
                            } else if (targetKey.contains(":crypto:")) {
                                val json = JSONObject(eng.analyzeCryptoLiveJson(targetKey))
                                val acc = json.getJSONObject("accumulation_zone")
                                val dist = json.getJSONObject("distribution_zone")
                                val setup = json.getJSONObject("setup")
                                val card = LiveCryptoCard(
                                    symbol = json.optString("symbol"),
                                    spotPrice = json.optDouble("spot_price"),
                                    markPrice = if (json.isNull("mark_price")) null else json.optDouble("mark_price"),
                                    cvdNet = json.optDouble("cvd_net"),
                                    cvdBias = json.optString("cvd_bias"),
                                    tradeCount = json.optInt("trade_count"),
                                    spreadBps = json.optDouble("spread_bps"),
                                    obImbalancePct = json.optDouble("orderbook_imbalance") * 100.0,
                                    valPrice = json.optDouble("val_price"),
                                    pocPrice = json.optDouble("poc_price"),
                                    vahPrice = json.optDouble("vah_price"),
                                    openInterest = if (json.isNull("open_interest")) null else json.optDouble("open_interest"),
                                    oiDeltaPct = if (json.isNull("oi_delta_pct")) null else json.optDouble("oi_delta_pct"),
                                    fundingPct = if (json.isNull("funding_rate_pct")) null else json.optDouble("funding_rate_pct"),
                                    wyckoffPhase = json.optString("wyckoff_phase"),
                                    accRange = "%.2f – %.2f (%.1f%% vol)".format(acc.optDouble("low"), acc.optDouble("high"), acc.optDouble("volume_share_pct")),
                                    distRange = "%.2f – %.2f (%.1f%% vol)".format(dist.optDouble("low"), dist.optDouble("high"), dist.optDouble("volume_share_pct")),
                                    direction = setup.optString("direction"),
                                    entryRange = "%.2f – %.2f".format(setup.optDouble("entry_zone_low"), setup.optDouble("entry_zone_high")),
                                    stopLoss = setup.optDouble("stop_loss"),
                                    tp1 = setup.optDouble("take_profit_1"),
                                    tp2 = setup.optDouble("take_profit_2"),
                                    rrSummary = "%.2fR / %.2fR".format(setup.optDouble("risk_reward_1"), setup.optDouble("risk_reward_2")),
                                    disclaimer = json.optString("disclaimer"),
                                )
                                val syncedSignal = MobileSignal(
                                    instrumentKey = targetKey,
                                    direction = when {
                                        card.direction.contains("Long", ignoreCase = true) -> "buy"
                                        card.direction.contains("Short", ignoreCase = true) -> "sell"
                                        else -> "hold"
                                    },
                                    score = card.obImbalancePct.toInt().coerceIn(-100, 100),
                                    strategyVersion = "crypto-flow",
                                    invalidationPrice = "%.2f USDT".format(card.stopLoss),
                                    freshness = "live",
                                    reason = "${card.symbol} spot %.2f USDT (${card.wyckoffPhase}). Spot CVD is ${card.cvdBias} with %.2f bps spread.".format(
                                        card.spotPrice,
                                        card.spreadBps
                                    )
                                )
                                val freshnessText = "Updated live · Binance Spot & Gate.io OI"
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            liveBusy = false,
                                            liveCrypto = card,
                                            signal = syncedSignal,
                                            cryptoByKey = cur.cryptoByKey + (targetKey to card),
                                            signalByKey = cur.signalByKey + (targetKey to syncedSignal),
                                            statusByKey = cur.statusByKey + (targetKey to freshnessText),
                                            errorByKey = cur.errorByKey - targetKey,
                                            errorMessage = null,
                                            statusMessage = freshnessText
                                        )
                                    }
                                }
                            } else {
                                val json = JSONObject(eng.analyzeForexM5LiveJson(targetKey))
                                val setup = json.getJSONObject("setup")
                                val replay = setup.getJSONObject("replay")
                                val card = LiveForexCard(
                                    pair = setup.optString("pair"),
                                    asOf = json.optString("as_of"),
                                    barsCount = json.optInt("bars_count"),
                                    lastClose = setup.optDouble("last_close"),
                                    direction = setup.optString("direction"),
                                    confidence = setup.optDouble("confidence"),
                                    entryPrice = setup.optDouble("entry_price"),
                                    stopLoss = setup.optDouble("stop_loss"),
                                    stopPips = setup.optDouble("stop_pips"),
                                    tp1 = setup.optDouble("take_profit_1"),
                                    tp1Pips = setup.optDouble("tp1_pips"),
                                    tp2 = setup.optDouble("take_profit_2"),
                                    tp2Pips = setup.optDouble("tp2_pips"),
                                    spreadPips = setup.optDouble("estimated_spread_pips"),
                                    indicatorsSummary = "EMA9 %.3f · EMA20 %.3f · EMA50 %.3f · RSI14 %.1f · ADX %.1f".format(
                                        setup.optDouble("ema9"),
                                        setup.optDouble("ema20"),
                                        setup.optDouble("ema50"),
                                        setup.optDouble("rsi14"),
                                        setup.optDouble("adx14"),
                                    ),
                                    replaySummary = "%d trades · %.1f%% win · %+.1f pips · PF %.2f · Max DD %.1f pips".format(
                                        replay.optInt("total_trades"),
                                        replay.optDouble("win_rate_pct"),
                                        replay.optDouble("net_pips"),
                                        replay.optDouble("profit_factor"),
                                        replay.optDouble("max_drawdown_pips"),
                                    ),
                                )
                                val syncedSignal = MobileSignal(
                                    instrumentKey = targetKey,
                                    direction = when {
                                        card.direction.equals("Long", ignoreCase = true) -> "buy"
                                        card.direction.equals("Short", ignoreCase = true) -> "sell"
                                        else -> "hold"
                                    },
                                    score = ((card.confidence * 100.0).toInt()).let {
                                        if (card.direction.equals("Short", ignoreCase = true)) -it else it
                                    },
                                    strategyVersion = "fx-m5",
                                    invalidationPrice = "%.3f".format(card.stopLoss),
                                    freshness = "live M5",
                                    reason = "${card.pair} M5 setup at %.3f (${card.barsCount} bars, %.1f pip spread). Stop %.3f, TP1 %.3f.".format(
                                        card.lastClose,
                                        card.spreadPips,
                                        card.stopLoss,
                                        card.tp1
                                    )
                                )
                                val freshnessText = "Updated live M5 · Yahoo Finance (${card.barsCount} bars)"
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            liveBusy = false,
                                            liveForex = card,
                                            signal = syncedSignal,
                                            forexByKey = cur.forexByKey + (targetKey to card),
                                            signalByKey = cur.signalByKey + (targetKey to syncedSignal),
                                            statusByKey = cur.statusByKey + (targetKey to freshnessText),
                                            errorByKey = cur.errorByKey - targetKey,
                                            errorMessage = null,
                                            statusMessage = freshnessText
                                        )
                                    }
                                }
                            }
                        } catch (t: Throwable) {
                            val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    cur.copy(
                                        liveBusy = false,
                                        errorMessage = null,
                                        errorByKey = cur.errorByKey + (targetKey to mapped)
                                    )
                                }
                            }
                        }
                    }
                }

                MarketPlusMobileApp(
                    state = state,
                    onSelectTab = { nextTab -> updateState { it.copy(tab = nextTab) } },
                    onSelectSymbol = { key ->
                        updateState { it.copy(selectedKey = key) }
                        lifecycleScope.launch(Dispatchers.IO) {
                            val eng = rustEngine ?: return@launch
                            val b = eng.getBars(key, state.interval, 200u).map {
                                MobileBar(it.openTs, it.closeTs, it.open, it.high, it.low, it.close, it.volume, it.volumeKind, it.providerId)
                            }
                            val overlays = loadChartOverlays(eng, key, state.interval)
                            withContext(Dispatchers.Main) {
                                updateState {
                                    it.copy(
                                        bars = b,
                                        ma7 = overlays.ma7,
                                        ma30 = overlays.ma30,
                                        ma50 = overlays.ma50,
                                        patterns = overlays.patterns,
                                    )
                                }
                            }
                        }
                    },
                    onRefreshFeed = triggerRefresh,
                    onExplainAi = {
                        val key = state.selectedKey
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val exp = eng.explainGrounded(key, state.interval, "trend signal", state.locale.name.lowercase())
                                withContext(Dispatchers.Main) {
                                    updateState {
                                        it.copy(
                                            explanation = MobileExplanation(
                                                asOf = exp.asOf,
                                                thesis = exp.thesis,
                                                evidenceIds = exp.evidenceIds,
                                                risks = exp.risks,
                                                abstain = exp.abstain,
                                                runtimeMode = if (it.liteRtReady) "On-device model" else "Offline summary"
                                            )
                                        )
                                    }
                                }
                            } catch (t: Throwable) {
                                val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(errorByKey = it.errorByKey + (key to mapped)) }
                                }
                            }
                        }
                    },
                    onSubmitPaperBuy = {
                        val key = state.selectedKey
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val px = state.bars.lastOrNull()?.close?.toString() ?: "44000"
                                val qty = if (key.startsWith("IDX:")) "100" else "0.01"
                                eng.submitPaperOrder("mob-${System.currentTimeMillis()}", key, "buy", qty, px)
                                val port = eng.paperPortfolioJson()
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(portfolioJson = port, errorByKey = it.errorByKey - key, statusMessage = "Paper order recorded.") }
                                }
                            } catch (t: Throwable) {
                                val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(errorByKey = it.errorByKey + (key to mapped)) }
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
                                updateState { it.copy(killSwitchActive = res, portfolioJson = port) }
                            }
                        }
                    },
                    onToggleTheme = { updateState { it.copy(darkTheme = !it.darkTheme) } },
                    onToggleLocale = {
                        updateState {
                            it.copy(locale = if (it.locale == AppLocale.EN) AppLocale.ID else AppLocale.EN)
                        }
                    },
                    onExportEncrypted = { pass ->
                        runCatching { rustEngine?.exportEncryptedBundleJson(pass) ?: "{}" }
                            .getOrElse { "{\"error\":\"${it.message}\"}" }
                    },
                    onRunLiveAnalysis = triggerLiveAnalysis,
                    onRetry = {
                        if (state.tab == MobileNavTab.Research) {
                            triggerLiveAnalysis(state.selectedKey)
                        } else {
                            triggerRefresh()
                        }
                    }
                )
            }
        }
    }
}
