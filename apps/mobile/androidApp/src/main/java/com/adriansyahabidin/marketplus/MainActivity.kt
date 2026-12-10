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
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import uniffi.market_plus_ffi.MobileEngine
import java.io.File
import java.time.Instant
import java.util.concurrent.atomic.AtomicLong

class MainActivity : ComponentActivity() {
    private var rustEngine: MobileEngine? = null

    private fun parseJournalTrack(eng: MobileEngine): JournalTrackRecordCard? = runCatching {
        val o = JSONObject(eng.journalTrackRecordJson(""))
        JournalTrackRecordCard(
            totalLogged = o.optInt("total_logged"),
            evaluatedCount = o.optInt("evaluated_count"),
            openCount = o.optInt("open_count"),
            wins = o.optInt("wins"),
            losses = o.optInt("losses"),
            expiredCount = o.optInt("expired_count"),
            noTradeCount = o.optInt("no_trade_count"),
            hitRatePct = if (o.isNull("hit_rate_pct")) null else o.optDouble("hit_rate_pct"),
            expectancyR = if (o.isNull("expectancy_r")) null else o.optDouble("expectancy_r"),
        )
    }.getOrNull()

    private fun parseJournalEntries(eng: MobileEngine): List<JournalEntryCard> = runCatching {
        val arr = JSONArray(eng.listRecommendationsJson("", 50u))
        buildList {
            for (i in 0 until arr.length()) {
                val item = arr.optJSONObject(i) ?: continue
                val e = item.optJSONObject("entry") ?: continue
                val iid = e.optJSONObject("instrument_id")
                val ev = if (item.isNull("eval")) null else item.optJSONObject("eval")
                add(
                    JournalEntryCard(
                        id = e.optString("id"),
                        symbol = iid?.optString("symbol") ?: "?",
                        providerId = e.optString("provider_id"),
                        direction = e.optString("direction"),
                        entryLow = e.optDouble("entry_low"),
                        entryHigh = e.optDouble("entry_high"),
                        stopLoss = e.optDouble("stop_loss"),
                        tp1 = e.optDouble("tp1"),
                        issuedAsOfTs = e.optLong("issued_as_of_ts"),
                        status = ev?.optString("status") ?: "open",
                        realizedR = if (ev == null || ev.isNull("realized_r")) null else ev.optDouble("realized_r"),
                        sameCandleAmbiguous = ev?.optBoolean("same_candle_ambiguous", false) ?: false,
                    )
                )
            }
        }
    }.getOrDefault(emptyList())

    private fun parseManualPositions(eng: MobileEngine): List<ManualPositionCard> = runCatching {
        val arr = JSONArray(eng.listManualPositionsJson())
        buildList {
            for (i in 0 until arr.length()) {
                val o = arr.optJSONObject(i) ?: continue
                val iid = o.optJSONObject("instrument_id")
                add(
                    ManualPositionCard(
                        id = o.optString("id"),
                        symbol = iid?.optString("symbol") ?: "?",
                        side = o.optString("side"),
                        entryPrice = o.optDouble("entry_price"),
                        qty = o.optDouble("qty"),
                        status = o.optString("status"),
                        exitPrice = if (o.isNull("exit_price")) null else o.optDouble("exit_price"),
                        notes = o.optString("notes"),
                    )
                )
            }
        }
    }.getOrDefault(emptyList())

    private fun parseProviderStatuses(eng: MobileEngine): List<ProviderStatusCard> = runCatching {
        val arr = JSONArray(eng.providerStatusesJson())
        buildList {
            for (i in 0 until arr.length()) {
                val o = arr.optJSONObject(i) ?: continue
                add(
                    ProviderStatusCard(
                        id = o.optString("id"),
                        name = o.optString("name"),
                        entitlement = o.optString("entitlement"),
                        configured = o.optBoolean("configured"),
                        healthy = o.optBoolean("healthy"),
                        delayLabel = o.optString("delay_label"),
                        lastLatencyMs = if (o.isNull("last_latency_ms")) null else o.optLong("last_latency_ms"),
                        lastError = if (o.isNull("last_error")) null else o.optString("last_error"),
                    )
                )
            }
        }
    }.getOrDefault(emptyList())

    private fun parseForecastCardJson(raw: String): MobileForecastCard? = runCatching {
        val o = JSONObject(raw)
        MobileForecastCard(
            instrumentKey = o.optString("instrument_key"),
            horizonDays = o.optInt("horizon_days", 7),
            modelName = o.optString("model_name"),
            promoted = o.optBoolean("promoted", false),
            statusLabel = o.optString("status_label"),
            spotPrice = o.optDouble("spot_price"),
            q10Price = o.optDouble("q10_price"),
            q50Price = o.optDouble("q50_price"),
            q90Price = o.optDouble("q90_price"),
            q10Ret = o.optDouble("q10_ret"),
            q50Ret = o.optDouble("q50_ret"),
            q90Ret = o.optDouble("q90_ret"),
            coverage80 = o.optDouble("coverage_80_oos"),
            pinballOos = o.optDouble("pinball_loss_oos"),
            pinballM0 = o.optDouble("baseline_m0_pinball"),
            pinballM1 = o.optDouble("baseline_m1_pinball"),
            foldsEvaluated = o.optInt("folds_evaluated"),
            disclaimer = o.optString("disclaimer"),
            calendarId = o.optString("calendar_id", ""),
            maeOos = if (o.isNull("mae")) null else o.optDouble("mae"),
            rmseOos = if (o.isNull("rmse")) null else o.optDouble("rmse"),
            directionalAccuracy = if (o.isNull("directional_accuracy")) null else o.optDouble("directional_accuracy"),
            sampleCount = o.optInt("sample_count", 0),
            regimeLabel = o.optString("regime_label", ""),
        )
    }.getOrNull()

    private fun parseMaturedScoresJson(raw: String): MobileMaturedScoreSummary? = runCatching {
        val arr = JSONArray(raw)
        var inBand = 0
        var sumQ50 = 0.0
        for (i in 0 until arr.length()) {
            val o = arr.optJSONObject(i) ?: continue
            if (o.optBoolean("in_80_band", false)) inBand += 1
            sumQ50 += o.optDouble("pinball_q50", 0.0)
        }
        MobileMaturedScoreSummary(
            count = arr.length(),
            inBandCount = inBand,
            avgPinballQ50 = if (arr.length() > 0) sumQ50 / arr.length() else null,
        )
    }.getOrNull()

    private fun parseQuantBacktestJson(raw: String): MobileQuantBacktestCard? = runCatching {
        val o = JSONObject(raw)
        val m = o.getJSONObject("metrics")
        val cb = o.optJSONObject("cost_breakdown")
        val eqArr = o.optJSONArray("equity_curve") ?: JSONArray()
        val curve = buildList {
            for (i in 0 until eqArr.length()) {
                val p = eqArr.optJSONObject(i) ?: continue
                add(
                    MobileEquityPoint(
                        ts = p.optLong("ts"),
                        equity = p.optDouble("equity"),
                        drawdownPct = p.optDouble("drawdown_pct"),
                    )
                )
            }
        }
        val trArr = o.optJSONArray("trades") ?: JSONArray()
        val trades = buildList {
            for (i in 0 until trArr.length()) {
                val t = trArr.optJSONObject(i) ?: continue
                add(
                    MobileBacktestTrade(
                        side = t.optString("side"),
                        timestamp = t.optLong("timestamp"),
                        qty = t.optDouble("qty"),
                        price = t.optDouble("price"),
                        fees = t.optDouble("fees"),
                        pnl = if (t.isNull("pnl")) null else t.optDouble("pnl"),
                    )
                )
            }
        }
        MobileQuantBacktestCard(
            strategyId = o.optString("strategy_id"),
            totalReturnPct = m.optDouble("total_return_pct"),
            sharpeRatio = m.optDouble("sharpe"),
            maxDrawdownPct = m.optDouble("max_drawdown_pct"),
            winRatePct = m.optDouble("win_rate_pct"),
            tradeCount = m.optInt("trade_count"),
            feesPaid = cb?.optDouble("total_fees") ?: 0.0,
            slippagePaid = cb?.optDouble("total_slippage") ?: 0.0,
            configHash = o.optString("config_hash"),
            engineVersion = o.optString("engine_version"),
            disclaimer = o.optString("disclaimer"),
            cagrPct = m.optDouble("cagr_pct"),
            profitFactor = m.optDouble("profit_factor"),
            equityCurve = curve,
            trades = trades,
        )
    }.getOrNull()

    private fun parseAiConsensusJson(raw: String): MobileAiConsensusCard? = runCatching {
        val o = JSONObject(raw)
        val arr = o.optJSONArray("roles") ?: JSONArray()
        val roles = buildList {
            for (i in 0 until arr.length()) {
                val r = arr.optJSONObject(i) ?: continue
                add(
                    MobileAiRoleBrief(
                        role = r.optString("role"),
                        summary = r.optString("summary"),
                        citations = parseStringList(r.optJSONArray("cited_fact_ids")),
                    )
                )
            }
        }
        val offline = o.optBoolean("offline_fallback", true)
        MobileAiConsensusCard(
            verdict = "${roles.size} brief sections",
            mode = if (offline) "Offline Deterministic Brief" else "On-Device Brief",
            modelName = o.optString("model_used"),
            summary = o.optString("synthesis"),
            roles = roles,
            disclaimer = o.optString("disclaimer"),
        )
    }.getOrNull()

    private fun parseFundamentalsJson(raw: String): List<MobileFundamentalDetail> = runCatching {
        val arr = JSONArray(raw)
        fun optD(obj: JSONObject, k: String): Double? = if (obj.isNull(k)) null else obj.optDouble(k)
        buildList {
            for (i in arr.length() - 1 downTo 0) {
                val snap = arr.optJSONObject(i) ?: continue
                val r = snap.optJSONObject("ratios") ?: continue
                val rating = snap.optJSONObject("rating") ?: continue
                add(
                    MobileFundamentalDetail(
                        periodEnd = r.optString("period_end"),
                        rating = rating.optString("rating"),
                        score = rating.optDouble("composite_score"),
                        peRatio = optD(r, "pe_ratio"),
                        pbRatio = optD(r, "pb_ratio"),
                        roePct = optD(r, "roe_pct"),
                        nimPct = optD(r, "nim_pct"),
                        nplPct = optD(r, "npl_pct"),
                        carPct = optD(r, "car_pct"),
                        ldrPct = optD(r, "ldr_pct"),
                        casaPct = optD(r, "casa_pct"),
                        netMarginPct = optD(r, "net_margin_pct"),
                        reconciled = r.optBoolean("balance_sheet_reconciled", false),
                        drivers = parseStringList(rating.optJSONArray("drivers")),
                        sourceUrl = snap.optString("source_url"),
                    )
                )
            }
        }
    }.getOrDefault(emptyList())

    private fun parseBrokerFlowJson(raw: String): MobileBrokerFlowSummary? = runCatching {
        val o = JSONObject(raw)
        fun parseRows(arr: JSONArray?): List<MobileBrokerRow> = buildList {
            if (arr != null) {
                for (i in 0 until arr.length()) {
                    val b = arr.optJSONObject(i) ?: continue
                    add(
                        MobileBrokerRow(
                            brokerCode = b.optString("broker_code"),
                            investorType = b.optString("investor_type"),
                            buyValue = b.optDouble("buy_value"),
                            sellValue = b.optDouble("sell_value"),
                            netValue = b.optDouble("net_value"),
                        )
                    )
                }
            }
        }
        MobileBrokerFlowSummary(
            windowSessions = o.optInt("window_sessions"),
            phaseLabel = o.optString("phase_label"),
            bandarmologyScore = o.optDouble("bandarmology_score"),
            skewTop3 = o.optDouble("skew_top3"),
            hhiConcentration = o.optDouble("hhi_concentration"),
            foreignNetValue = o.optDouble("foreign_net_value"),
            topBuyers = parseRows(o.optJSONArray("top_buyers")),
            topSellers = parseRows(o.optJSONArray("top_sellers")),
            disclaimer = o.optString("disclaimer"),
        )
    }.getOrNull()

    private fun parseDoubleArray(obj: JSONObject, key: String): List<Double?> {
        val arr = obj.optJSONArray(key) ?: return emptyList()
        return List(arr.length()) { idx -> if (arr.isNull(idx)) null else arr.optDouble(idx) }
    }

    private fun parseNewsSentimentJson(raw: String): List<MobileNewsSentiment> = runCatching {
        val arr = JSONArray(raw)
        buildList {
            for (i in 0 until arr.length()) {
                val item = arr.optJSONObject(i) ?: continue
                val doc = item.optJSONObject("document") ?: continue
                val sent = if (item.isNull("sentiment")) null else item.optJSONObject("sentiment")
                val spansArr = sent?.optJSONArray("evidence_spans")
                val spans = if (spansArr != null) {
                    List(spansArr.length()) { idx -> spansArr.optString(idx) }.filter { it.isNotBlank() }
                } else emptyList()
                add(
                    MobileNewsSentiment(
                        id = doc.optString("id"),
                        title = doc.optString("title"),
                        sourceName = doc.optString("source_name"),
                        sourceUrl = doc.optString("source_url"),
                        publishedTs = doc.optLong("published_ts"),
                        score = sent?.let { if (it.isNull("score")) null else it.optDouble("score") },
                        uncertainty = sent?.let { if (it.isNull("uncertainty")) null else it.optDouble("uncertainty") },
                        evidenceSpans = spans,
                    )
                )
            }
        }
    }.getOrDefault(emptyList())

    private fun parseModelCardJson(raw: String): MobileModelCard? = runCatching {
        val o = JSONObject(raw)
        MobileModelCard(
            modelName = o.optString("model_name"),
            version = o.optString("version"),
            trainSamples = o.optInt("train_samples"),
            testSamples = o.optInt("test_samples"),
            embargoBars = o.optInt("embargo_bars"),
            modelBrier = o.optDouble("model_brier_score"),
            baselineBrier = o.optDouble("naive_baseline_brier_score"),
            modelLogLoss = if (o.isNull("model_log_loss")) null else o.optDouble("model_log_loss"),
            baselineLogLoss = if (o.isNull("naive_baseline_log_loss")) null else o.optDouble("naive_baseline_log_loss"),
            modelBalancedAccuracy = if (o.isNull("model_balanced_accuracy")) null else o.optDouble("model_balanced_accuracy"),
            baselineBalancedAccuracy = if (o.isNull("naive_baseline_balanced_accuracy")) null else o.optDouble("naive_baseline_balanced_accuracy"),
            psiDrift = o.optDouble("psi_drift"),
        )
    }.getOrNull()

    private fun parseInstrumentsJson(raw: String): List<MobileInstrument> = runCatching {
        val arr = JSONArray(raw)
        buildList {
            for (i in 0 until arr.length()) {
                val o = arr.optJSONObject(i) ?: continue
                val iid = o.optJSONObject("id") ?: continue
                val venue = iid.optString("venue")
                val symbol = iid.optString("symbol")
                val assetClass = iid.optString("asset_class")
                val quoteCurrency = iid.optString("quote_currency")
                add(
                    MobileInstrument(
                        canonicalKey = "$venue:$symbol:$assetClass:$quoteCurrency",
                        venue = venue,
                        symbol = symbol,
                        assetClass = assetClass,
                        quoteCurrency = quoteCurrency,
                        name = o.optString("name", symbol),
                        timezone = o.optString("timezone", "UTC"),
                        tickSize = o.optString("tick_size", if (assetClass == "equity") "1" else "0.0001"),
                        lotSize = o.optString("lot_size", if (assetClass == "equity") "100" else "0.001"),
                        sector = if (o.isNull("sector")) null else o.optString("sector")
                    )
                )
            }
        }
    }.getOrDefault(emptyList())

    private fun instrumentToJson(inst: MobileInstrument): String = JSONObject().apply {
        put("id", JSONObject().apply {
            put("venue", inst.venue)
            put("symbol", inst.symbol)
            put("asset_class", inst.assetClass)
            put("quote_currency", inst.quoteCurrency)
        })
        put("name", inst.name)
        put("tick_size", inst.tickSize)
        put("lot_size", inst.lotSize)
        put("timezone", inst.timezone)
        put("sector", inst.sector ?: JSONObject.NULL)
        put("active", true)
    }.toString()

    private fun parseQuoteJson(key: String, raw: String): MobileQuote? = runCatching {
        val o = JSONObject(raw)
        MobileQuote(
            instrumentKey = key,
            price = o.optDouble("price"),
            changePct24h = o.optDouble("change_pct").takeIf { it.isFinite() },
            providerId = o.optString("provider_id"),
            marketState = o.optString("market_state", "LIVE"),
            asOfTs = o.optLong("as_of_ts"),
        )
    }.getOrNull()

    private fun parseBatchQuotesJson(raw: String): Map<String, MobileQuote> = runCatching {
        val arr = JSONArray(raw)
        buildMap {
            for (i in 0 until arr.length()) {
                val o = arr.optJSONObject(i) ?: continue
                val iid = o.optJSONObject("instrument_id") ?: continue
                val key = "${iid.optString("venue")}:${iid.optString("symbol")}:${iid.optString("asset_class")}:${iid.optString("quote_currency")}"
                put(
                    key,
                    MobileQuote(
                        instrumentKey = key,
                        price = o.optDouble("price"),
                        changePct24h = o.optDouble("change_pct").takeIf { it.isFinite() },
                        providerId = o.optString("provider_id"),
                        marketState = o.optString("market_state", "LIVE"),
                        asOfTs = o.optLong("as_of_ts"),
                    )
                )
            }
        }
    }.getOrDefault(emptyMap())

    private fun parseStringList(arr: JSONArray?): List<String> {
        if (arr == null) return emptyList()
        return List(arr.length()) { idx -> arr.optString(idx) }.filter { it.isNotBlank() }
    }

    private fun parseDrawingsJson(key: String, raw: String): List<MobileDrawing> = runCatching {
        val arr = JSONArray(raw)
        buildList {
            for (i in 0 until arr.length()) {
                val o = arr.optJSONObject(i) ?: continue
                val ancArr = o.optJSONArray("anchors") ?: JSONArray()
                val anchors = buildList {
                    for (k in 0 until ancArr.length()) {
                        val a = ancArr.optJSONObject(k) ?: continue
                        val priceVal = a.optString("price").toDoubleOrNull() ?: a.optDouble("price", 0.0)
                        add(MobileDrawingAnchor(ts = a.optLong("ts"), price = priceVal))
                    }
                }
                val styleObj = o.optJSONObject("style_json")
                add(
                    MobileDrawing(
                        id = o.optString("id"),
                        instrumentKey = key,
                        interval = o.optString("interval", "1d"),
                        drawingType = o.optString("drawing_type", "trendline"),
                        anchors = anchors,
                        colorHex = styleObj?.optString("color", "#38BDF8") ?: "#38BDF8",
                        note = if (o.isNull("note")) null else o.optString("note"),
                        locked = o.optBoolean("locked", false),
                        hidden = o.optBoolean("hidden", false),
                        zOrder = o.optInt("z_order", 1),
                        revision = o.optInt("revision", 1),
                        updatedTs = o.optLong("updated_ts", 0L),
                    )
                )
            }
        }
    }.getOrDefault(emptyList())

    private fun drawingToJson(d: MobileDrawing): String {
        val parts = d.instrumentKey.split(":")
        return JSONObject().apply {
            put("id", d.id)
            put("instrument_id", JSONObject().apply {
                put("venue", parts.getOrElse(0) { "BINANCE" })
                put("symbol", parts.getOrElse(1) { "BTCUSDT" })
                put("asset_class", parts.getOrElse(2) { "crypto" })
                put("quote_currency", parts.getOrElse(3) { "USDT" })
            })
            put("interval", d.interval)
            put("workspace_id", "mobile")
            put("drawing_type", d.drawingType)
            put("anchors", JSONArray().apply {
                d.anchors.forEach { a ->
                    put(JSONObject().apply {
                        put("ts", a.ts)
                        put("price", "%.6f".format(a.price))
                    })
                }
            })
            put("style_json", JSONObject().apply { put("color", d.colorHex); put("width", 2) })
            put("note", d.note ?: JSONObject.NULL)
            put("locked", d.locked)
            put("hidden", d.hidden)
            put("z_order", d.zOrder)
            put("revision", d.revision)
            put("updated_ts", d.updatedTs)
        }.toString()
    }

    private data class ChartOverlayBundle(
        val ma7: List<Double?>,
        val ma20: List<Double?>,
        val ma30: List<Double?>,
        val ma45: List<Double?>,
        val ma50: List<Double?>,
        val rsi14: List<Double?>,
        val patterns: List<MobilePatternMarker>,
    )

    private fun loadChartOverlays(eng: MobileEngine, key: String, interval: String): ChartOverlayBundle {
        val indJson = runCatching { JSONObject(eng.calculateIndicatorsJson(key, interval)) }.getOrNull()
        val ma7 = indJson?.let { parseDoubleArray(it, "sma7") } ?: emptyList()
        val ma20 = indJson?.let { parseDoubleArray(it, "sma20") } ?: emptyList()
        val ma30 = indJson?.let { parseDoubleArray(it, "sma30") } ?: emptyList()
        val ma45 = indJson?.let { parseDoubleArray(it, "sma45") } ?: emptyList()
        val ma50 = indJson?.let { parseDoubleArray(it, "sma50") } ?: emptyList()
        val rsi14 = indJson?.let { parseDoubleArray(it, "rsi14") } ?: emptyList()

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
        return ChartOverlayBundle(ma7, ma20, ma30, ma45, ma50, rsi14, patterns)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val dbPath = File(filesDir, "market_plus_mobile.sqlite").absolutePath
        val cap = OnDeviceInferenceAdapter.inspectCapability(this)
        val settingsPrefs = getSharedPreferences("mp_settings_prefs", MODE_PRIVATE)
        val savedWorkEnabled = settingsPrefs.getBoolean("workmanager_enabled", false)

        setContent {
            var savedTabName by rememberSaveable { mutableStateOf(MobileNavTab.Markets.name) }
            var savedKey by rememberSaveable { mutableStateOf("BINANCE:BTCUSDT:crypto:USDT") }
            var savedDark by rememberSaveable { mutableStateOf(false) }
            var savedLocaleName by rememberSaveable { mutableStateOf(AppLocale.EN.name) }
            val freshSessionKeys = remember { mutableSetOf<String>() }
            val symbolLoadSeq = remember { AtomicLong(0L) }
            var symbolLoadJob by remember { mutableStateOf<Job?>(null) }
            var searchJob by remember { mutableStateOf<Job?>(null) }

            var state by remember {
                mutableStateOf(
                    MobileUiState(
                        tab = runCatching { MobileNavTab.valueOf(savedTabName) }.getOrDefault(MobileNavTab.Markets),
                        selectedKey = savedKey,
                        darkTheme = savedDark,
                        locale = AppLocale.valueOf(savedLocaleName),
                        workManagerEnabled = savedWorkEnabled,
                        deviceRamGb = cap.totalRamGb,
                        liteRtReady = cap.liteRtModelPresent,
                        statusMessage = null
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

            fun searchCatalog(query: String, filter: String) {
                searchJob?.cancel()
                val asset = filter.takeIf { it in listOf("equity", "crypto", "fx") }
                val needsProvider = filter != "watchlist" && (query.isNotBlank() || asset != null)
                updateState {
                    it.copy(searchQuery = query, assetFilter = filter, searchResults = emptyList(),
                        searching = needsProvider, searchFailed = false)
                }
                if (!needsProvider) return
                searchJob = lifecycleScope.launch {
                    delay(220)
                    val result = withContext(Dispatchers.IO) {
                        runCatching {
                            val engine = checkNotNull(rustEngine)
                            parseInstrumentsJson(engine.searchInstrumentsJson(query, asset))
                        }
                    }
                    updateState {
                        if (it.searchQuery != query || it.assetFilter != filter) it
                        else it.copy(searchResults = result.getOrDefault(emptyList()),
                            searching = false, searchFailed = result.isFailure)
                    }
                }
            }

            LaunchedEffect(Unit) {
                withContext(Dispatchers.IO) {
                    try {
                        val eng = MobileEngine.open(dbPath)
                        AndroidKeystoreSecrets.loadIntoEngine(applicationContext, eng)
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
                        val initialDrawings = parseDrawingsJson(
                            state.selectedKey,
                            runCatching { eng.listDrawingsJson(state.selectedKey, null) }.getOrDefault("[]")
                        )
                        val track = parseJournalTrack(eng)
                        val recs = parseJournalEntries(eng)
                        val positions = parseManualPositions(eng)
                        val provs = parseProviderStatuses(eng)
                        val wl = runCatching { eng.listWatchlist() }.getOrDefault(emptyList())
                        val staleMap = if (cachedBars.isNotEmpty()) {
                            mapOf(state.selectedKey to "Cached (as of ${Instant.ofEpochMilli(cachedBars.last().closeTs)}) — Stale until refreshed")
                        } else emptyMap()
                        withContext(Dispatchers.Main) {
                            state = state.copy(
                                instruments = insts,
                                bars = cachedBars,
                                ma7 = overlays.ma7,
                                ma20 = overlays.ma20,
                                ma30 = overlays.ma30,
                                ma45 = overlays.ma45,
                                ma50 = overlays.ma50,
                                rsi14 = overlays.rsi14,
                                patterns = overlays.patterns,
                                drawingsByKey = state.drawingsByKey + (state.selectedKey to initialDrawings),
                                journalTrackRecord = track,
                                journalEntries = recs,
                                manualPositions = positions,
                                providers = provs,
                                watchlistKeys = wl,
                                cachedStaleByKey = staleMap
                            )
                        }
                        val initialQuote = runCatching { eng.fetchLiveQuoteJson(state.selectedKey) }
                            .getOrNull()?.let { parseQuoteJson(state.selectedKey, it) }
                        val batchQuotes = parseBatchQuotesJson(
                            runCatching { eng.fetchBatchQuotesJson(insts.take(24).map { it.canonicalKey }) }.getOrDefault("[]")
                        )
                        val mergedQuotes = buildMap {
                            putAll(state.quoteByKey)
                            putAll(batchQuotes)
                            if (initialQuote != null) put(state.selectedKey, initialQuote)
                        }
                        if (mergedQuotes.isNotEmpty()) {
                            withContext(Dispatchers.Main) {
                                state = state.copy(quoteByKey = mergedQuotes)
                            }
                        }
                    } catch (t: Throwable) {
                        withContext(Dispatchers.Main) {
                            state = state.copy(errorMessage = "Unable to open local workspace: ${t.message}")
                        }
                    }
                }
            }

            MarketPlusTheme(darkTheme = state.darkTheme) {
                fun loadSymbolWorkspace(targetKey: String, targetIv: String, targetRange: String, forceRefresh: Boolean) {
                    val seq = symbolLoadSeq.incrementAndGet()
                    symbolLoadJob?.cancel()
                    updateState { cur ->
                        val switched = cur.selectedKey != targetKey || cur.interval != targetIv
                        cur.copy(
                            selectedKey = targetKey,
                            interval = targetIv,
                            rangeCode = targetRange,
                            selectedDrawingId = null,
                            activeTool = MobileDrawingTool.NONE,
                            bars = if (switched) emptyList() else cur.bars,
                            ma7 = if (switched) emptyList() else cur.ma7,
                            ma20 = if (switched) emptyList() else cur.ma20,
                            ma30 = if (switched) emptyList() else cur.ma30,
                            ma45 = if (switched) emptyList() else cur.ma45,
                            ma50 = if (switched) emptyList() else cur.ma50,
                            patterns = if (switched) emptyList() else cur.patterns,
                            signal = if (switched) null else cur.signal,
                            loading = true,
                            errorMessage = null,
                            errorByKey = cur.errorByKey - targetKey,
                        )
                    }
                    symbolLoadJob = lifecycleScope.launch(Dispatchers.IO) {
                        try {
                            val eng = rustEngine ?: error("Engine unavailable")
                            val quote = runCatching { eng.fetchLiveQuoteJson(targetKey) }
                                .getOrNull()?.let { parseQuoteJson(targetKey, it) }
                            if (quote != null) {
                                withContext(Dispatchers.Main) {
                                    if (symbolLoadSeq.get() == seq) {
                                        updateState { it.copy(quoteByKey = it.quoteByKey + (targetKey to quote)) }
                                    }
                                }
                            }
                            val rawBars = if (forceRefresh) {
                                eng.refreshBarsRange(targetKey, targetIv, targetRange, 250u)
                            } else {
                                val cached = eng.getBars(targetKey, targetIv, 250u)
                                cached.ifEmpty { eng.refreshBarsRange(targetKey, targetIv, targetRange, 250u) }
                            }
                            if (symbolLoadSeq.get() != seq) return@launch
                            val mappedBars = rawBars.map {
                                MobileBar(it.openTs, it.closeTs, it.open, it.high, it.low, it.close, it.volume, it.volumeKind, it.providerId)
                            }
                            val overlays = if (mappedBars.isNotEmpty()) loadChartOverlays(eng, targetKey, targetIv) else ChartOverlayBundle(emptyList(), emptyList(), emptyList(), emptyList(), emptyList(), emptyList(), emptyList())
                            val sig = if (mappedBars.isNotEmpty()) runCatching { eng.evaluateSignal(targetKey, targetIv) }.getOrNull() else null
                            val mobSig = sig?.let {
                                MobileSignal(it.instrumentKey, it.direction, it.score, it.strategyVersion, it.invalidationPrice, it.freshness, it.reason)
                            }
                            val drawings = parseDrawingsJson(
                                targetKey,
                                runCatching { eng.listDrawingsJson(targetKey, null) }.getOrDefault("[]")
                            )
                            val cachedNews = parseNewsSentimentJson(
                                runCatching { eng.listNewsSentimentJson(targetKey, 20u) }.getOrDefault("[]")
                            )
                            val batchQuotes = if (forceRefresh) {
                                val keys = state.instruments.take(24).map { it.canonicalKey }
                                if (keys.isNotEmpty()) {
                                    parseBatchQuotesJson(runCatching { eng.fetchBatchQuotesJson(keys) }.getOrDefault("[]"))
                                } else emptyMap()
                            } else emptyMap()
                            if (forceRefresh || rawBars.isNotEmpty()) {
                                freshSessionKeys.add(targetKey)
                            }
                            val fundList = if (targetKey.contains(":equity:")) {
                                runCatching { parseFundamentalsJson(eng.getFundamentalsJson(targetKey)) }.getOrDefault(emptyList())
                            } else emptyList()
                            val brokerFlow = if (targetKey.contains(":equity:")) {
                                runCatching { parseBrokerFlowJson(eng.getBrokerFlowJson(targetKey)) }.getOrNull()
                            } else null
                            val provs = parseProviderStatuses(eng)
                            val staleBanner = if (mappedBars.isNotEmpty() && !freshSessionKeys.contains(targetKey)) {
                                mapOf(targetKey to "Cached (as of ${Instant.ofEpochMilli(mappedBars.last().closeTs)}) — Stale until refreshed")
                            } else emptyMap()
                            withContext(Dispatchers.Main) {
                                if (symbolLoadSeq.get() != seq) return@withContext
                                updateState { cur ->
                                    cur.copy(
                                        loading = false,
                                        bars = mappedBars,
                                        ma7 = overlays.ma7,
                                        ma20 = overlays.ma20,
                                        ma30 = overlays.ma30,
                                        ma45 = overlays.ma45,
                                        ma50 = overlays.ma50,
                                        rsi14 = overlays.rsi14,
                                        patterns = overlays.patterns,
                                        drawingsByKey = cur.drawingsByKey + (targetKey to drawings),
                                        newsByKey = cur.newsByKey + (targetKey to cachedNews),
                                        quoteByKey = cur.quoteByKey + batchQuotes + (if (quote != null) mapOf(targetKey to quote) else emptyMap()),
                                        signal = mobSig,
                                        signalByKey = if (mobSig != null) cur.signalByKey + (targetKey to mobSig) else cur.signalByKey,
                                        fundamentalsByKey = if (fundList.isNotEmpty()) cur.fundamentalsByKey + (targetKey to fundList) else cur.fundamentalsByKey,
                                        brokerFlowByKey = if (brokerFlow != null) cur.brokerFlowByKey + (targetKey to brokerFlow) else cur.brokerFlowByKey,
                                        providers = provs,
                                        cachedStaleByKey = (cur.cachedStaleByKey - targetKey) + staleBanner,
                                        statusMessage = null,
                                        statusByKey = cur.statusByKey + (targetKey to (quote?.marketState ?: "Updated")),
                                        errorByKey = cur.errorByKey - targetKey,
                                    )
                                }
                            }
                        } catch (t: Throwable) {
                            if (symbolLoadSeq.get() != seq) return@launch
                            val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                            withContext(Dispatchers.Main) {
                                if (symbolLoadSeq.get() != seq) return@withContext
                                updateState { cur ->
                                    cur.copy(
                                        loading = false,
                                        errorMessage = null,
                                        errorByKey = cur.errorByKey + (targetKey to mapped)
                                    )
                                }
                            }
                        }
                    }
                }

                val triggerRefresh: () -> Unit = {
                    loadSymbolWorkspace(state.selectedKey, state.interval, state.rangeCode, forceRefresh = true)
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
                                val idxSess = if (json.isNull("idx_session_status")) null else json.optJSONObject("idx_session_status")?.optString("session_state")
                                val card = LiveEquityCard(
                                    symbol = json.optString("symbol"),
                                    asOfDate = json.optString("as_of_date"),
                                    retrievedTs = json.optLong("retrieved_ts"),
                                    priceSource = json.optString("price_source"),
                                    idxSessionState = idxSess,
                                    corporateActionsCount = json.optInt("corporate_actions_count"),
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
                                    indicatorsSummary = "SMA20 %.0f · SMA30 %.0f · SMA45 %.0f · RSI14 %.1f · ADX %.1f".format(
                                        tech.optDouble("sma20"),
                                        tech.optDouble("sma30"),
                                        tech.optDouble("sma45"),
                                        tech.optDouble("rsi14"),
                                        tech.optDouble("adx14"),
                                    ),
                                    isWatchOnly = setup.optBoolean("is_watch_only", setup.optString("signal").equals("Hold", true)),
                                    warnings = parseStringList(setup.optJSONArray("warnings")),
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
                                val freshnessText = "As of ${card.asOfDate} · ${card.priceSource}"
                                freshSessionKeys.add(targetKey)
                                val fundList = runCatching { parseFundamentalsJson(eng.getFundamentalsJson(targetKey)) }.getOrDefault(emptyList())
                                val brokerFlow = runCatching { parseBrokerFlowJson(eng.getBrokerFlowJson(targetKey)) }.getOrNull()
                                val track = parseJournalTrack(eng)
                                val recs = parseJournalEntries(eng)
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            liveBusy = false,
                                            liveEquity = card,
                                            signal = syncedSignal,
                                            equityByKey = cur.equityByKey + (targetKey to card),
                                            signalByKey = cur.signalByKey + (targetKey to syncedSignal),
                                            fundamentalsByKey = if (fundList.isNotEmpty()) cur.fundamentalsByKey + (targetKey to fundList) else cur.fundamentalsByKey,
                                            brokerFlowByKey = if (brokerFlow != null) cur.brokerFlowByKey + (targetKey to brokerFlow) else cur.brokerFlowByKey,
                                            statusByKey = cur.statusByKey + (targetKey to freshnessText),
                                            cachedStaleByKey = cur.cachedStaleByKey - targetKey,
                                            errorByKey = cur.errorByKey - targetKey,
                                            journalTrackRecord = track,
                                            journalEntries = recs,
                                            errorMessage = null,
                                            statusMessage = null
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
                                    spotProvider = json.optString("spot_provider"),
                                    spotVenue = json.optString("spot_venue"),
                                    retrievedTs = json.optLong("retrieved_ts"),
                                    derivativesStatus = json.optString("derivatives_status"),
                                    cvdNet = if (json.isNull("cvd_net")) null else json.optDouble("cvd_net"),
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
                                    isWatchOnly = setup.optBoolean("is_watch_only", setup.optString("direction").contains("Neutral", true)),
                                    warnings = parseStringList(setup.optJSONArray("warnings")),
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
                                    reason = "${card.symbol} spot %.2f USDT (${card.spotVenue}, ${card.wyckoffPhase}). Spot CVD is ${card.cvdBias} with %.2f bps spread.".format(
                                        card.spotPrice,
                                        card.spreadBps
                                    )
                                )
                                val freshnessText = "Live · ${card.spotVenue}"
                                freshSessionKeys.add(targetKey)
                                val track = parseJournalTrack(eng)
                                val recs = parseJournalEntries(eng)
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            liveBusy = false,
                                            liveCrypto = card,
                                            signal = syncedSignal,
                                            cryptoByKey = cur.cryptoByKey + (targetKey to card),
                                            signalByKey = cur.signalByKey + (targetKey to syncedSignal),
                                            statusByKey = cur.statusByKey + (targetKey to freshnessText),
                                            cachedStaleByKey = cur.cachedStaleByKey - targetKey,
                                            errorByKey = cur.errorByKey - targetKey,
                                            journalTrackRecord = track,
                                            journalEntries = recs,
                                            errorMessage = null,
                                            statusMessage = null
                                        )
                                    }
                                }
                            } else {
                                val json = JSONObject(eng.analyzeForexM5LiveJson(targetKey))
                                val setup = json.getJSONObject("setup")
                                val replay = setup.getJSONObject("replay")
                                val obsSpread = if (setup.isNull("observed_spread_pips")) null else setup.optDouble("observed_spread_pips")
                                val digits = if (setup.optString("pair").contains("JPY")) 3 else 5
                                val fmt = "%.${digits}f"
                                val card = LiveForexCard(
                                    pair = setup.optString("pair"),
                                    asOf = json.optString("as_of"),
                                    source = json.optString("source"),
                                    retrievedTs = json.optLong("retrieved_ts"),
                                    volumeKind = setup.optString("volume_kind", "unavailable"),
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
                                    observedSpreadPips = obsSpread,
                                    replaySpreadAssumptionPips = setup.optDouble("historical_test_spread_assumption_pips", 1.2),
                                    indicatorsSummary = "EMA9 $fmt · EMA20 $fmt · EMA50 $fmt · RSI14 %.1f · ADX %.1f".format(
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
                                    isWatchOnly = setup.optString("direction").contains("Neutral", true) || setup.optString("direction").contains("Hold", true),
                                    warnings = if (setup.optString("direction").contains("Neutral", true)) listOf("Neutral M5 setup — wait for directional confirmation.") else emptyList(),
                                )
                                val spreadNote = obsSpread?.let { "%.1f pip observed spread".format(it) } ?: "Spread N/A on public M5"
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
                                    invalidationPrice = fmt.format(card.stopLoss),
                                    freshness = "live M5",
                                    reason = "${card.pair} M5 setup at $fmt (${card.barsCount} bars, $spreadNote). Stop $fmt, TP1 $fmt.".format(
                                        card.lastClose,
                                        card.stopLoss,
                                        card.tp1
                                    )
                                )
                                val freshnessText = "Live M5 · ${card.source}"
                                freshSessionKeys.add(targetKey)
                                val track = parseJournalTrack(eng)
                                val recs = parseJournalEntries(eng)
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            liveBusy = false,
                                            liveForex = card,
                                            signal = syncedSignal,
                                            forexByKey = cur.forexByKey + (targetKey to card),
                                            signalByKey = cur.signalByKey + (targetKey to syncedSignal),
                                            statusByKey = cur.statusByKey + (targetKey to freshnessText),
                                            cachedStaleByKey = cur.cachedStaleByKey - targetKey,
                                            errorByKey = cur.errorByKey - targetKey,
                                            journalTrackRecord = track,
                                            journalEntries = recs,
                                            errorMessage = null,
                                            statusMessage = null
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

                fun runForecastFor(key: String, horizon: Int) {
                    updateState { it.copy(forecastHorizon = if (horizon == 20) 20 else 7, forecastBusy = true) }
                    lifecycleScope.launch(Dispatchers.IO) {
                        try {
                            val eng = rustEngine ?: error("Engine unavailable")
                            val card = parseForecastCardJson(eng.runForecastJson(key, horizon.toUInt(), true))
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    cur.copy(
                                        forecastBusy = false,
                                        forecastByKey = if (card != null) cur.forecastByKey + (key to card) else cur.forecastByKey,
                                        statusMessage = card?.let { "${it.horizonDays}D Forecast: ${it.statusLabel}" }
                                    )
                                }
                            }
                        } catch (t: Throwable) {
                            val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                            withContext(Dispatchers.Main) {
                                updateState {
                                    it.copy(
                                        forecastBusy = false,
                                        errorByKey = it.errorByKey + (key to mapped)
                                    )
                                }
                            }
                        }
                    }
                }

                fun scoreMaturedFor(key: String) {
                    updateState { it.copy(forecastBusy = true) }
                    lifecycleScope.launch(Dispatchers.IO) {
                        try {
                            val eng = rustEngine ?: error("Engine unavailable")
                            val summary = parseMaturedScoresJson(eng.scoreMaturedForecastsJson(key))
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    cur.copy(
                                        forecastBusy = false,
                                        maturedScoresByKey = if (summary != null) cur.maturedScoresByKey + (key to summary) else cur.maturedScoresByKey,
                                        statusMessage = summary?.let { "Matured forecasts scored: ${it.count}" }
                                    )
                                }
                            }
                        } catch (t: Throwable) {
                            val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                            withContext(Dispatchers.Main) {
                                updateState { it.copy(forecastBusy = false, errorByKey = it.errorByKey + (key to mapped)) }
                            }
                        }
                    }
                }

                fun runBacktestFor(key: String, strategyId: String) {
                    val feeVal = state.backtestFeeBps.toDoubleOrNull()
                    val slipVal = state.backtestSlippageBps.toDoubleOrNull()
                    val lookback = state.backtestLookbackDays.coerceAtLeast(30).toUInt()
                    updateState { it.copy(backtestStrategyId = strategyId, backtestBusy = true) }
                    lifecycleScope.launch(Dispatchers.IO) {
                        try {
                            val eng = rustEngine ?: error("Engine unavailable")
                            val card = parseQuantBacktestJson(
                                eng.runQuantBacktestConfiguredJson(key, strategyId, feeVal, slipVal, lookback)
                            )
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    cur.copy(
                                        backtestBusy = false,
                                        backtestByKey = if (card != null) cur.backtestByKey + (key to card) else cur.backtestByKey,
                                        statusMessage = null
                                    )
                                }
                            }
                        } catch (t: Throwable) {
                            val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                            withContext(Dispatchers.Main) {
                                updateState { it.copy(backtestBusy = false, errorByKey = it.errorByKey + (key to mapped)) }
                            }
                        }
                    }
                }

                fun runAiConsensusFor(key: String) {
                    updateState { it.copy(aiConsensusBusy = true) }
                    lifecycleScope.launch(Dispatchers.IO) {
                        try {
                            val eng = rustEngine ?: error("Engine unavailable")
                            val card = parseAiConsensusJson(eng.runAiAnalystsJson(key, null))
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    cur.copy(
                                        aiConsensusBusy = false,
                                        aiConsensusByKey = if (card != null) cur.aiConsensusByKey + (key to card) else cur.aiConsensusByKey,
                                        statusMessage = null
                                    )
                                }
                            }
                        } catch (t: Throwable) {
                            val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                            withContext(Dispatchers.Main) {
                                updateState { it.copy(aiConsensusBusy = false, errorByKey = it.errorByKey + (key to mapped)) }
                            }
                        }
                    }
                }

                MarketPlusMobileApp(
                    state = state,
                    onSelectTab = { nextTab -> updateState { it.copy(tab = nextTab, fullscreenChart = false, statusMessage = null) } },
                    onSelectSymbol = { key -> loadSymbolWorkspace(key, state.interval, state.rangeCode, forceRefresh = false) },
                    onSearchQueryChange = { query -> searchCatalog(query, state.assetFilter) },
                    onAssetFilterChange = { filter -> searchCatalog(state.searchQuery, filter) },
                    onMarketSortChange = { sort -> updateState { it.copy(marketSort = sort) } },
                    onSelectSearchInstrument = { inst ->
                        lifecycleScope.launch(Dispatchers.IO) {
                            runCatching {
                                rustEngine?.ensureInstrumentJson(instrumentToJson(inst))
                            }
                            withContext(Dispatchers.Main) {
                                updateState { cur ->
                                    val exists = cur.instruments.any { it.canonicalKey == inst.canonicalKey }
                                    cur.copy(instruments = if (exists) cur.instruments else cur.instruments + inst)
                                }
                                loadSymbolWorkspace(inst.canonicalKey, state.interval, state.rangeCode, forceRefresh = false)
                            }
                        }
                    },
                    onSelectInterval = { iv ->
                        loadSymbolWorkspace(state.selectedKey, iv, state.rangeCode, forceRefresh = true)
                    },
                    onSelectRange = { rc ->
                        loadSymbolWorkspace(state.selectedKey, state.interval, rc, forceRefresh = true)
                    },
                    onSelectChartStyle = { st -> updateState { it.copy(chartStyle = st) } },
                    onSelectDrawingTool = { tool -> updateState { it.copy(activeTool = tool) } },
                    onSelectDrawing = { id -> updateState { it.copy(selectedDrawingId = id) } },
                    onCommitNewDrawing = { tool, anchors, note ->
                        val key = state.selectedKey
                        val iv = state.interval
                        val existing = state.activeDrawings()
                        val d = MobileDrawing(
                            id = "dr-${System.currentTimeMillis()}-${(100..999).random()}",
                            instrumentKey = key,
                            interval = iv,
                            drawingType = tool.wireName,
                            anchors = anchors,
                            colorHex = "#38BDF8",
                            note = note,
                            locked = false,
                            hidden = false,
                            zOrder = existing.size + 1,
                            revision = 1,
                            updatedTs = System.currentTimeMillis(),
                        )
                        updateState { cur ->
                            val curList = cur.drawingsByKey[key].orEmpty()
                            cur.copy(
                                undoDrawings = cur.undoDrawings + listOf(curList),
                                redoDrawings = emptyList(),
                                drawingsByKey = cur.drawingsByKey + (key to (curList + d)),
                                selectedDrawingId = d.id,
                                statusMessage = "Saved ${tool.label} on ${key.split(":").getOrNull(1) ?: key}"
                            )
                        }
                        lifecycleScope.launch(Dispatchers.IO) {
                            runCatching { rustEngine?.saveDrawingJson(drawingToJson(d)) }
                        }
                    },
                    onUpdateDrawing = { updated, persist ->
                        val key = state.selectedKey
                        updateState { cur ->
                            val curList = cur.drawingsByKey[key].orEmpty()
                            cur.copy(drawingsByKey = cur.drawingsByKey + (key to curList.map { if (it.id == updated.id) updated else it }))
                        }
                        if (persist) {
                            lifecycleScope.launch(Dispatchers.IO) {
                                runCatching { rustEngine?.saveDrawingJson(drawingToJson(updated)) }
                            }
                        }
                    },
                    onDeleteDrawing = { id ->
                        val key = state.selectedKey
                        val curList = state.activeDrawings()
                        val target = curList.firstOrNull { it.id == id }
                        if (target?.locked != true) {
                            updateState { cur ->
                                cur.copy(
                                    undoDrawings = cur.undoDrawings + listOf(curList),
                                    redoDrawings = emptyList(),
                                    drawingsByKey = cur.drawingsByKey + (key to curList.filterNot { it.id == id }),
                                    selectedDrawingId = if (cur.selectedDrawingId == id) null else cur.selectedDrawingId,
                                )
                            }
                            lifecycleScope.launch(Dispatchers.IO) {
                                runCatching { rustEngine?.deleteDrawing(id) }
                            }
                        }
                    },
                    onUndoDrawing = {
                        val key = state.selectedKey
                        val prev = state.undoDrawings.lastOrNull()
                        if (prev != null) {
                            val current = state.activeDrawings()
                            updateState { cur ->
                                cur.copy(
                                    undoDrawings = cur.undoDrawings.dropLast(1),
                                    redoDrawings = cur.redoDrawings + listOf(current),
                                    drawingsByKey = cur.drawingsByKey + (key to prev),
                                )
                            }
                            lifecycleScope.launch(Dispatchers.IO) {
                                runCatching {
                                    val eng = rustEngine ?: return@launch
                                    val prevIds = prev.map { it.id }.toSet()
                                    current.filterNot { it.id in prevIds }.forEach { eng.deleteDrawing(it.id) }
                                    prev.forEach { eng.saveDrawingJson(drawingToJson(it)) }
                                }
                            }
                        }
                    },
                    onRedoDrawing = {
                        val key = state.selectedKey
                        val next = state.redoDrawings.lastOrNull()
                        if (next != null) {
                            val current = state.activeDrawings()
                            updateState { cur ->
                                cur.copy(
                                    redoDrawings = cur.redoDrawings.dropLast(1),
                                    undoDrawings = cur.undoDrawings + listOf(current),
                                    drawingsByKey = cur.drawingsByKey + (key to next),
                                )
                            }
                            lifecycleScope.launch(Dispatchers.IO) {
                                runCatching {
                                    val eng = rustEngine ?: return@launch
                                    val nextIds = next.map { it.id }.toSet()
                                    current.filterNot { it.id in nextIds }.forEach { eng.deleteDrawing(it.id) }
                                    next.forEach { eng.saveDrawingJson(drawingToJson(it)) }
                                }
                            }
                        }
                    },
                    onToggleMagnetSnap = { updateState { it.copy(magnetSnap = !it.magnetSnap) } },
                    onToggleFullscreenChart = { updateState { it.copy(fullscreenChart = !it.fullscreenChart) } },
                    onTogglePlanOnChart = { updateState { it.copy(showPlanOnChart = !it.showPlanOnChart) } },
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
                                                runtimeMode = if (it.liteRtReady) "On-device synthesis" else "Deterministic synthesis"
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
                    onEvaluateJournal = {
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                eng.evaluateJournalJson(120u)
                                val track = parseJournalTrack(eng)
                                val recs = parseJournalEntries(eng)
                                withContext(Dispatchers.Main) {
                                    updateState {
                                        it.copy(
                                            journalTrackRecord = track,
                                            journalEntries = recs,
                                            statusMessage = "Journal evaluated against recorded bars."
                                        )
                                    }
                                }
                            } catch (t: Throwable) {
                                val mapped = UiErrorMapper.fromThrowable(t, state.locale)
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(errorMessage = mapped.message) }
                                }
                            }
                        }
                    },
                    onAddManualPosition = { side, entryPrice, qty, notes ->
                        val key = state.selectedKey
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val posId = eng.addManualPosition(key, side, entryPrice, qty, notes)
                                val positions = parseManualPositions(eng)
                                withContext(Dispatchers.Main) {
                                    updateState {
                                        it.copy(
                                            manualPositions = positions,
                                            statusMessage = "Logged manual position note $posId (no execution)."
                                        )
                                    }
                                }
                            } catch (t: Throwable) {
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(errorMessage = t.message) }
                                }
                            }
                        }
                    },
                    onCloseManualPosition = { posId, exitPrice ->
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                eng.closeManualPosition(posId, exitPrice)
                                val positions = parseManualPositions(eng)
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(manualPositions = positions) }
                                }
                            } catch (t: Throwable) {
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(errorMessage = t.message) }
                                }
                            }
                        }
                    },
                    onTestProvider = { providerId ->
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val res = JSONObject(eng.testProviderConnectionJson(providerId))
                                val provs = parseProviderStatuses(eng)
                                val msg = "${res.optString("name")}: " + if (res.optBoolean("healthy")) {
                                    "Connected (${res.optLong("last_latency_ms")}ms)"
                                } else {
                                    res.optString("last_error", "Unavailable")
                                }
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(providers = provs, statusMessage = msg) }
                                }
                            } catch (t: Throwable) {
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(errorMessage = t.message) }
                                }
                            }
                        }
                    },
                    onSaveApiKey = { keyName, value ->
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                eng.setProviderCredential(keyName, value)
                                AndroidKeystoreSecrets.saveSecret(applicationContext, keyName, value)
                                val provs = parseProviderStatuses(eng)
                                withContext(Dispatchers.Main) {
                                    updateState {
                                        it.copy(
                                            providers = provs,
                                            statusMessage = "Saved read-only key ($keyName) in Android Keystore."
                                        )
                                    }
                                }
                            } catch (t: Throwable) {
                                withContext(Dispatchers.Main) {
                                    updateState { it.copy(errorMessage = "Rejected API key: ${t.message}") }
                                }
                            }
                        }
                    },
                    onToggleWatchlist = { key ->
                        lifecycleScope.launch(Dispatchers.IO) {
                            runCatching {
                                val eng = rustEngine ?: return@launch
                                eng.upsertWatchlist(key, state.watchlistKeys.size)
                                val wl = eng.listWatchlist()
                                withContext(Dispatchers.Main) {
                                    updateState {
                                        it.copy(
                                            watchlistKeys = wl,
                                            statusMessage = "Pinned ${key.split(":").getOrNull(1) ?: key} to watchlist."
                                        )
                                    }
                                }
                            }
                        }
                    },
                    onToggleWorkManager = { enabled ->
                        settingsPrefs.edit().putBoolean("workmanager_enabled", enabled).apply()
                        MarketRefreshWorker.schedulePeriodicRefresh(applicationContext, enabled)
                        updateState {
                            it.copy(
                                workManagerEnabled = enabled,
                                statusMessage = if (enabled) "Background 15m Wi-Fi/battery-safe refresh enabled." else "Background periodic refresh disabled."
                            )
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
                    onRefreshNewsSentiment = {
                        val key = state.selectedKey
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val rows = parseNewsSentimentJson(eng.refreshNewsSentimentJson(key))
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            newsByKey = cur.newsByKey + (key to rows),
                                            statusMessage = "Loaded ${rows.size} sourced headline(s) for ${key.split(":").getOrNull(1) ?: key}."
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
                    onEvaluateMlBaseline = {
                        val key = state.selectedKey
                        val iv = state.interval
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                val card = parseModelCardJson(eng.trainEvalMlBaselineJson(key, iv))
                                withContext(Dispatchers.Main) {
                                    if (card != null) {
                                        updateState { cur ->
                                            cur.copy(
                                                modelCardByKey = cur.modelCardByKey + (key to card),
                                                statusMessage = "Evaluated ${card.modelName} (${card.trainSamples}/${card.testSamples})."
                                            )
                                        }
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
                    onSelectForecastHorizon = { h ->
                        updateState { it.copy(forecastHorizon = if (h == 20) 20 else 7) }
                    },
                    onRunForecast = { horizon ->
                        runForecastFor(state.selectedKey, horizon)
                    },
                    onCommandInputChange = { txt -> updateState { it.copy(commandInput = txt) } },
                    onScoreMaturedForecasts = { scoreMaturedFor(state.selectedKey) },
                    onSelectBacktestStrategy = { sid -> updateState { it.copy(backtestStrategyId = sid) } },
                    onRunQuantBacktest = { sid -> runBacktestFor(state.selectedKey, sid) },
                    onRunAiConsensus = { runAiConsensusFor(state.selectedKey) },
                    onToggleMa = { updateState { it.copy(showMa = !it.showMa) } },
                    onToggleRsi = { updateState { it.copy(showRsi = !it.showRsi) } },
                    onToggleVolume = { updateState { it.copy(showVolume = !it.showVolume) } },
                    onBacktestFeeBpsChange = { txt -> updateState { it.copy(backtestFeeBps = txt) } },
                    onBacktestSlippageBpsChange = { txt -> updateState { it.copy(backtestSlippageBps = txt) } },
                    onBacktestLookbackChange = { days -> updateState { it.copy(backtestLookbackDays = days) } },
                    onImportBrokerFlow = { path ->
                        val key = state.selectedKey
                        lifecycleScope.launch(Dispatchers.IO) {
                            try {
                                val eng = rustEngine ?: error("Engine unavailable")
                                eng.importAuthorizedFileJson("broker_flow", key, path)
                                val flow = parseBrokerFlowJson(eng.getBrokerFlowJson(key))
                                withContext(Dispatchers.Main) {
                                    updateState { cur ->
                                        cur.copy(
                                            brokerFlowByKey = if (flow != null) cur.brokerFlowByKey + (key to flow) else cur.brokerFlowByKey,
                                            statusMessage = "Imported IDX broker flow file."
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
                    onExecuteCommand = { rawCmd ->
                        val parsed = MobileCommandParser.parse(rawCmd)
                        if (parsed != null) {
                            lifecycleScope.launch(Dispatchers.IO) {
                                val eng = rustEngine
                                val symQ = parsed.symbolQuery
                                var resolvedKey = state.selectedKey
                                if (symQ != null && eng != null) {
                                    val localMatch = state.instruments.firstOrNull {
                                        it.symbol.equals(symQ, ignoreCase = true) ||
                                            it.canonicalKey.contains(":$symQ:", ignoreCase = true)
                                    }
                                    val chosen = localMatch ?: runCatching {
                                        parseInstrumentsJson(eng.searchInstrumentsJson(symQ, null)).firstOrNull()
                                    }.getOrNull()
                                    if (chosen != null) {
                                        runCatching { eng.ensureInstrumentJson(instrumentToJson(chosen)) }
                                        resolvedKey = chosen.canonicalKey
                                        withContext(Dispatchers.Main) {
                                            updateState { cur ->
                                                val exists = cur.instruments.any { it.canonicalKey == chosen.canonicalKey }
                                                cur.copy(instruments = if (exists) cur.instruments else cur.instruments + chosen)
                                            }
                                        }
                                    }
                                }
                                withContext(Dispatchers.Main) {
                                    if (resolvedKey != state.selectedKey) {
                                        loadSymbolWorkspace(resolvedKey, state.interval, state.rangeCode, forceRefresh = false)
                                    }
                                    when (parsed.mnemonic) {
                                        "GP" -> updateState { it.copy(tab = MobileNavTab.Chart, statusMessage = "Executed: $rawCmd") }
                                        "JRN" -> updateState { it.copy(tab = MobileNavTab.Journal, statusMessage = "Executed: $rawCmd") }
                                        "FC" -> {
                                            val h = parsed.arg?.trim()?.toIntOrNull()?.let { if (it == 20) 20 else 7 } ?: state.forecastHorizon
                                            runForecastFor(resolvedKey, h)
                                        }
                                        "BT" -> {
                                            val sid = parsed.arg?.trim()?.ifBlank { null } ?: state.backtestStrategyId
                                            runBacktestFor(resolvedKey, sid)
                                        }
                                        "AI", "BRIEF" -> runAiConsensusFor(resolvedKey)
                                        else -> triggerLiveAnalysis(resolvedKey)
                                    }
                                }
                            }
                        }
                    },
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
