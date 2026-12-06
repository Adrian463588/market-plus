package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.*
import java.text.NumberFormat
import java.util.Locale
import kotlin.math.max
import kotlin.math.min

private fun formatCurrencyAmount(raw: String): String {
    val d = raw.toDoubleOrNull() ?: return raw
    return NumberFormat.getNumberInstance(Locale.US).apply {
        maximumFractionDigits = 2
    }.format(d)
}

@Composable
private fun TabIcon(tab: MobileNavTab, tint: Color) {
    Canvas(modifier = Modifier.size(20.dp)) {
        val w = size.width
        val h = size.height
        val stroke = Stroke(width = 3.2f, cap = StrokeCap.Round)
        when (tab) {
            MobileNavTab.Markets -> {
                val p = Path().apply {
                    moveTo(w * 0.14f, h * 0.72f)
                    lineTo(w * 0.38f, h * 0.45f)
                    lineTo(w * 0.60f, h * 0.58f)
                    lineTo(w * 0.86f, h * 0.26f)
                }
                drawPath(p, color = tint, style = stroke)
            }
            MobileNavTab.Chart -> {
                drawLine(tint, Offset(w * 0.32f, h * 0.18f), Offset(w * 0.32f, h * 0.82f), strokeWidth = 2.6f)
                drawRect(tint, Offset(w * 0.22f, h * 0.36f), Size(w * 0.20f, h * 0.28f))
                drawLine(tint, Offset(w * 0.68f, h * 0.14f), Offset(w * 0.68f, h * 0.78f), strokeWidth = 2.6f)
                drawRect(tint, Offset(w * 0.58f, h * 0.28f), Size(w * 0.20f, h * 0.32f))
            }
            MobileNavTab.Research -> {
                drawCircle(tint, radius = w * 0.28f, center = Offset(w * 0.44f, h * 0.44f), style = stroke)
                drawLine(tint, Offset(w * 0.64f, h * 0.64f), Offset(w * 0.84f, h * 0.84f), strokeWidth = 3.4f, cap = StrokeCap.Round)
            }
            MobileNavTab.Portfolio -> {
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.16f, h * 0.24f),
                    size = Size(w * 0.68f, h * 0.54f),
                    cornerRadius = CornerRadius(4f, 4f),
                    style = stroke
                )
                drawLine(tint, Offset(w * 0.16f, h * 0.44f), Offset(w * 0.84f, h * 0.44f), strokeWidth = 2.6f)
            }
            MobileNavTab.Settings -> {
                drawCircle(tint, radius = w * 0.18f, center = Offset(w * 0.5f, h * 0.5f), style = stroke)
                drawLine(tint, Offset(w * 0.5f, h * 0.14f), Offset(w * 0.5f, h * 0.25f), strokeWidth = 3f, cap = StrokeCap.Round)
                drawLine(tint, Offset(w * 0.5f, h * 0.75f), Offset(w * 0.5f, h * 0.86f), strokeWidth = 3f, cap = StrokeCap.Round)
                drawLine(tint, Offset(h * 0.14f, h * 0.5f), Offset(h * 0.25f, h * 0.5f), strokeWidth = 3f, cap = StrokeCap.Round)
                drawLine(tint, Offset(h * 0.75f, h * 0.5f), Offset(h * 0.86f, h * 0.5f), strokeWidth = 3f, cap = StrokeCap.Round)
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MarketPlusMobileApp(
    state: MobileUiState,
    onSelectTab: (MobileNavTab) -> Unit,
    onSelectSymbol: (String) -> Unit,
    onRefreshFeed: () -> Unit,
    onExplainAi: () -> Unit,
    onSubmitPaperBuy: () -> Unit,
    onToggleKillSwitch: (Boolean) -> Unit,
    onToggleTheme: () -> Unit,
    onToggleLocale: () -> Unit,
    onExportEncrypted: (String) -> String,
    onRunLiveAnalysis: (String) -> Unit,
) {
    var showChartSheet by remember { mutableStateOf(false) }
    var passphrase by remember { mutableStateOf("market-plus-sync") }
    var exportedJson by remember { mutableStateOf("") }
    val cardBorder = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing),
        topBar = {
            Surface(
                color = MaterialTheme.colorScheme.surface,
                tonalElevation = 0.dp,
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Column {
                        Text(
                            text = "Market Plus",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Bold
                        )
                        Text(
                            text = state.selectedKey.split(":").getOrNull(1) ?: "BTCUSDT",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    Surface(
                        color = MaterialTheme.colorScheme.tertiaryContainer,
                        shape = RoundedCornerShape(8.dp)
                    ) {
                        Text(
                            text = "Paper Mode",
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.Bold
                        )
                    }
                }
            }
        },
        bottomBar = {
            NavigationBar(containerColor = MaterialTheme.colorScheme.surface) {
                MobileNavTab.entries.forEach { tab ->
                    val label = MobileStrings.tabLabel(tab, state.locale)
                    val selected = state.tab == tab
                    val tint = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant
                    NavigationBarItem(
                        selected = selected,
                        onClick = { onSelectTab(tab) },
                        icon = { TabIcon(tab = tab, tint = tint) },
                        label = { Text(label) },
                        modifier = Modifier
                            .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
                            .semantics { contentDescription = "Open $label tab" }
                    )
                }
            }
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .padding(padding)
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            state.errorMessage?.let { err ->
                Card(
                    colors = CardDefaults.cardColors(containerColor = MarketPlusPalette.PastelRose),
                    border = BorderStroke(1.dp, MarketPlusPalette.LightDown)
                ) {
                    Text(
                        text = err,
                        color = MarketPlusPalette.LightDown,
                        modifier = Modifier.padding(12.dp),
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }

            state.statusMessage?.let { msg ->
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
                    border = cardBorder
                ) {
                    Text(
                        text = msg,
                        modifier = Modifier.padding(12.dp),
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }

            when (state.tab) {
                MobileNavTab.Markets -> {
                    Button(
                        onClick = onRefreshFeed,
                        modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                    ) {
                        Text(if (state.loading) "Updating Prices..." else "Refresh Prices")
                    }
                    LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(state.instruments, key = { it.canonicalKey }) { inst ->
                            val selected = inst.canonicalKey == state.selectedKey
                            Card(
                                onClick = {
                                    onSelectSymbol(inst.canonicalKey)
                                    onSelectTab(MobileNavTab.Chart)
                                },
                                colors = CardDefaults.cardColors(
                                    containerColor = if (selected) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surface
                                ),
                                border = cardBorder,
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 56.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth().padding(14.dp),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Column {
                                        Text(inst.symbol, fontWeight = FontWeight.Bold)
                                        Text(
                                            "${inst.venue} · ${inst.timezone}",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant
                                        )
                                    }
                                    Text(
                                        inst.assetClass.replaceFirstChar { it.uppercase() },
                                        style = MaterialTheme.typography.labelMedium,
                                        color = MaterialTheme.colorScheme.primary
                                    )
                                }
                            }
                        }
                    }
                }

                MobileNavTab.Chart -> {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Button(
                            onClick = onRefreshFeed,
                            modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text("Refresh")
                        }
                        OutlinedButton(
                            onClick = { showChartSheet = true },
                            modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text("Price Table")
                        }
                    }
                    if (state.bars.isEmpty()) {
                        Card(modifier = Modifier.fillMaxWidth(), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface), border = cardBorder) {
                            Text(
                                text = "No price history saved yet. Tap Refresh to load crypto or FX prices, or import a backup in Settings.",
                                modifier = Modifier.padding(16.dp),
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                    } else {
                        TouchCandlestickCanvas(
                            bars = state.bars,
                            ma7 = state.ma7,
                            ma30 = state.ma30,
                            ma50 = state.ma50,
                            patterns = state.patterns,
                            darkTheme = state.darkTheme,
                            modifier = Modifier.fillMaxWidth().weight(1f)
                        )
                        val waveOrStruct = state.patterns.filter { it.category != "candlestick" || it.signal != null }
                        Text(
                            text = if (waveOrStruct.isEmpty()) {
                                "MA7 Teal · MA30 Blue · MA50 Amber"
                            } else {
                                "MA7 · MA30 · MA50 | Patterns: " + waveOrStruct.takeLast(3).joinToString(" · ") {
                                    if (it.signal != null) "${it.name} [${it.signal}]" else it.name
                                }
                            },
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }

                MobileNavTab.Research -> {
                    val scrollState = rememberScrollState()
                    val quickTargets = listOf(
                        "BBCA" to "IDX:BBCA:equity:IDR",
                        "LTCUSDT" to "BINANCE:LTCUSDT:crypto:USDT",
                        "BNBUSDT" to "BINANCE:BNBUSDT:crypto:USDT",
                        "USDJPY" to "FX_REF:USDJPY:fx:JPY",
                    )
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                            .verticalScroll(scrollState),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text("Live Market Research", fontWeight = FontWeight.Bold)
                                Text(
                                    "Tap a symbol below to fetch live market prices, fundamentals, order flow, or 5-minute FX setups.",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    quickTargets.forEach { (label, key) ->
                                        val isCurrent = state.selectedKey == key
                                        OutlinedButton(
                                            onClick = { onRunLiveAnalysis(key) },
                                            enabled = !state.liveBusy,
                                            contentPadding = PaddingValues(horizontal = 8.dp, vertical = 6.dp),
                                            colors = if (isCurrent) {
                                                ButtonDefaults.outlinedButtonColors(
                                                    containerColor = MaterialTheme.colorScheme.primaryContainer
                                                )
                                            } else {
                                                ButtonDefaults.outlinedButtonColors()
                                            },
                                            modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)
                                        ) {
                                            Text(label, style = MaterialTheme.typography.labelSmall, maxLines = 1)
                                        }
                                    }
                                }
                                Button(
                                    onClick = { onRunLiveAnalysis(state.selectedKey) },
                                    enabled = !state.liveBusy,
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text(if (state.liveBusy) "Running Live Analysis..." else "Run Live Analysis")
                                }
                            }
                        }

                        val equitySection: @Composable () -> Unit = {
                            state.liveEquity?.let { eq ->
                                Card(
                                    modifier = Modifier.fillMaxWidth(),
                                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                                    border = cardBorder
                                ) {
                                    Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                            verticalAlignment = Alignment.CenterVertically
                                        ) {
                                            Text("${eq.symbol} · Close %.0f IDR".format(eq.latestClose), fontWeight = FontWeight.Bold)
                                            Text(
                                                "${eq.signal} (%.0f%%)".format(eq.confidence * 100.0),
                                                fontWeight = FontWeight.Bold,
                                                color = if (eq.signal == "Buy") MarketPlusPalette.LightUp else if (eq.signal == "Sell") MarketPlusPalette.LightDown else MaterialTheme.colorScheme.primary
                                            )
                                        }
                                        Text("As of ${eq.asOfDate} (${eq.barsCount} bars) · Fundamental ${eq.rating} (%.0f/100)".format(eq.ratingScore), style = MaterialTheme.typography.bodySmall)
                                        Text(
                                            "Entry %.0f–%.0f · SL %.0f · TP1 %.0f (%.2fR) · TP2 %.0f (%.2fR)".format(
                                                eq.entryLow, eq.entryHigh, eq.stopLoss, eq.target1, eq.rr1, eq.target2, eq.rr2
                                            ),
                                            style = MaterialTheme.typography.bodySmall,
                                            fontWeight = FontWeight.SemiBold
                                        )
                                        Text(
                                            "P/E %.2fx · P/B %.2fx · ROE %.1f%% · Net Margin %.1f%%".format(
                                                eq.peRatio ?: 0.0, eq.pbRatio ?: 0.0, eq.roePct ?: 0.0, eq.netMarginPct ?: 0.0
                                            ),
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant
                                        )
                                        Text(eq.indicatorsSummary, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                }
                            }
                        }

                        val cryptoSection: @Composable () -> Unit = {
                            state.liveCrypto?.let { cr ->
                                Card(
                                    modifier = Modifier.fillMaxWidth(),
                                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                                    border = cardBorder
                                ) {
                                    Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                            verticalAlignment = Alignment.CenterVertically
                                        ) {
                                            Text("${cr.symbol} · Spot %.2f USDT".format(cr.spotPrice), fontWeight = FontWeight.Bold)
                                            Text(cr.direction, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
                                        }
                                        Text(cr.wyckoffPhase, style = MaterialTheme.typography.bodySmall, fontWeight = FontWeight.SemiBold)
                                        Text(
                                            "CVD (${cr.tradeCount} trades): %.2f (%s) · Spread %.2f bps · Book %+.1f%%".format(
                                                cr.cvdNet, cr.cvdBias, cr.spreadBps, cr.obImbalancePct
                                            ),
                                            style = MaterialTheme.typography.bodySmall
                                        )
                                        Text(
                                            "VAL %.2f · POC %.2f · VAH %.2f".format(cr.valPrice, cr.pocPrice, cr.vahPrice),
                                            style = MaterialTheme.typography.bodySmall
                                        )
                                        Text(
                                            "Accumulation: ${cr.accRange}",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MarketPlusPalette.LightUp,
                                            fontWeight = FontWeight.SemiBold
                                        )
                                        Text(
                                            "Distribution: ${cr.distRange}",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MarketPlusPalette.LightDown,
                                            fontWeight = FontWeight.SemiBold
                                        )
                                        cr.openInterest?.let { oi ->
                                            Text(
                                                "Perp OI %.0f (Δ %+.2f%%) · Funding %+.4f%%".format(oi, cr.oiDeltaPct ?: 0.0, cr.fundingPct ?: 0.0),
                                                style = MaterialTheme.typography.bodySmall,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant
                                            )
                                        }
                                        Text(
                                            "Entry ${cr.entryRange} · SL %.2f · TP1 %.2f · TP2 %.2f (${cr.rrSummary})".format(
                                                cr.stopLoss, cr.tp1, cr.tp2
                                            ),
                                            style = MaterialTheme.typography.bodySmall,
                                            fontWeight = FontWeight.SemiBold
                                        )
                                    }
                                }
                            }
                        }

                        val forexSection: @Composable () -> Unit = {
                            state.liveForex?.let { fx ->
                                Card(
                                    modifier = Modifier.fillMaxWidth(),
                                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                                    border = cardBorder
                                ) {
                                    Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                            verticalAlignment = Alignment.CenterVertically
                                        ) {
                                            Text("${fx.pair} (M5) · %.3f".format(fx.lastClose), fontWeight = FontWeight.Bold)
                                            Text(
                                                "${fx.direction} (%.0f%%)".format(fx.confidence * 100.0),
                                                fontWeight = FontWeight.Bold,
                                                color = if (fx.direction == "Long") MarketPlusPalette.LightUp else if (fx.direction == "Short") MarketPlusPalette.LightDown else MaterialTheme.colorScheme.primary
                                            )
                                        }
                                        Text("${fx.barsCount} M5 bars · Spread %.1f pips".format(fx.spreadPips), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        Text(
                                            "Entry %.3f · SL %.3f (%.1fp) · TP1 %.3f (+%.1fp) · TP2 %.3f (+%.1fp)".format(
                                                fx.entryPrice, fx.stopLoss, fx.stopPips, fx.tp1, fx.tp1Pips, fx.tp2, fx.tp2Pips
                                            ),
                                            style = MaterialTheme.typography.bodySmall,
                                            fontWeight = FontWeight.SemiBold
                                        )
                                        Text(fx.indicatorsSummary, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        Text("M5 Replay: ${fx.replaySummary}", style = MaterialTheme.typography.bodySmall)
                                    }
                                }
                            }
                        }

                        if (state.selectedKey.contains(":fx:")) {
                            forexSection(); cryptoSection(); equitySection()
                        } else if (state.selectedKey.contains(":crypto:")) {
                            cryptoSection(); forexSection(); equitySection()
                        } else {
                            equitySection(); cryptoSection(); forexSection()
                        }

                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Signal Summary", fontWeight = FontWeight.Bold)
                                val sig = state.signal
                                if (sig == null) {
                                    Text(
                                        "Refresh prices first to view trend score, invalidation price, and supporting factors.",
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        style = MaterialTheme.typography.bodySmall
                                    )
                                } else {
                                    Text(
                                        "${sig.direction.uppercase()} · Score ${sig.score}",
                                        fontWeight = FontWeight.SemiBold,
                                        color = MaterialTheme.colorScheme.primary
                                    )
                                    Text(sig.reason, style = MaterialTheme.typography.bodySmall)
                                    sig.invalidationPrice?.let {
                                        Text("Invalidation level: $it", color = MarketPlusPalette.LightDown, style = MaterialTheme.typography.bodySmall)
                                    }
                                }
                            }
                        }
                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Research Assistant", fontWeight = FontWeight.Bold)
                                Text(
                                    if (state.liteRtReady) {
                                        "On-device assistant ready (%.1f GB device memory)".format(state.deviceRamGb)
                                    } else {
                                        "Offline summary mode · Explains signals from verified local numbers"
                                    },
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                                Button(
                                    onClick = onExplainAi,
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Explain Signal")
                                }
                                state.explanation?.let { exp ->
                                    if (exp.abstain) {
                                        Text("Insufficient verified data to summarize.", color = MarketPlusPalette.LightDown, fontWeight = FontWeight.Bold)
                                    }
                                    Text(exp.thesis, style = MaterialTheme.typography.bodyMedium)
                                    Text("Sources: ${exp.evidenceIds.joinToString(", ")}", style = MaterialTheme.typography.bodySmall)
                                }
                            }
                        }
                    }
                }

                MobileNavTab.Portfolio -> {
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.tertiaryContainer),
                        border = cardBorder
                    ) {
                        Text(
                            text = MobileStrings.simulatedBanner(state.locale),
                            modifier = Modifier.fillMaxWidth().padding(12.dp),
                            style = MaterialTheme.typography.bodySmall,
                            fontWeight = FontWeight.SemiBold
                        )
                    }
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = cardBorder
                    ) {
                        val (cashFmt, equityFmt, pnlFmt, ccyLabel) = remember(state.portfolioJson) {
                            runCatching {
                                val obj = org.json.JSONObject(state.portfolioJson)
                                val ccy = obj.optString("currency", "IDR")
                                listOf(
                                    formatCurrencyAmount(obj.optString("cash", "100000000")),
                                    formatCurrencyAmount(obj.optString("equity", "100000000")),
                                    formatCurrencyAmount(obj.optString("realized_pnl", "0")),
                                    ccy
                                )
                            }.getOrElse { listOf("100,000,000", "100,000,000", "0", "IDR") }
                        }
                        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Column {
                                    Text("Cash ($ccyLabel)", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    Text(cashFmt, fontWeight = FontWeight.Bold, style = MaterialTheme.typography.bodyMedium)
                                }
                                Column {
                                    Text("Equity ($ccyLabel)", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    Text(equityFmt, fontWeight = FontWeight.Bold, style = MaterialTheme.typography.bodyMedium)
                                }
                                Column {
                                    Text("Realized PnL", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    Text(pnlFmt, fontWeight = FontWeight.Bold, style = MaterialTheme.typography.bodyMedium)
                                }
                            }
                            Button(
                                onClick = onSubmitPaperBuy,
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text("Place Paper Order")
                            }
                            OutlinedButton(
                                onClick = { onToggleKillSwitch(!state.killSwitchActive) },
                                border = BorderStroke(1.dp, MaterialTheme.colorScheme.error),
                                colors = ButtonDefaults.outlinedButtonColors(contentColor = MaterialTheme.colorScheme.error),
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text(if (state.killSwitchActive) "Resume Paper Trading" else "Pause Paper Trading")
                            }
                        }
                    }
                }

                MobileNavTab.Settings -> {
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = cardBorder
                    ) {
                        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                OutlinedButton(onClick = onToggleTheme, modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)) {
                                    Text(if (state.darkTheme) "Light Theme" else "Dark Theme")
                                }
                                OutlinedButton(onClick = onToggleLocale, modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)) {
                                    Text("Language: ${state.locale.name}")
                                }
                            }
                            OutlinedTextField(
                                value = passphrase,
                                onValueChange = { passphrase = it },
                                label = { Text("Backup Passphrase") },
                                modifier = Modifier.fillMaxWidth()
                            )
                            Text(
                                "Protects watchlists and chart notes. API keys are never included.",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                            Button(
                                onClick = { exportedJson = onExportEncrypted(passphrase) },
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text("Export Encrypted Backup")
                            }
                            if (exportedJson.isNotEmpty()) {
                                Text(exportedJson.take(240) + "...", style = MaterialTheme.typography.bodySmall)
                            }
                        }
                    }
                }
            }
        }
    }

    if (showChartSheet) {
        ModalBottomSheet(onDismissRequest = { showChartSheet = false }) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Recent Prices (Latest 8 Bars)", fontWeight = FontWeight.Bold)
                state.bars.takeLast(8).reversed().forEach { b ->
                    Text(
                        text = "O %.2f  H %.2f  L %.2f  C %.2f".format(b.open, b.high, b.low, b.close),
                        style = MaterialTheme.typography.bodySmall
                    )
                }
                Spacer(modifier = Modifier.height(16.dp))
            }
        }
    }
}

@Composable
fun TouchCandlestickCanvas(
    bars: List<MobileBar>,
    ma7: List<Double?> = emptyList(),
    ma30: List<Double?> = emptyList(),
    ma50: List<Double?> = emptyList(),
    patterns: List<MobilePatternMarker> = emptyList(),
    darkTheme: Boolean,
    modifier: Modifier = Modifier,
) {
    var zoom by remember { mutableFloatStateOf(1f) }
    var panOffset by remember { mutableFloatStateOf(0f) }

    val upColor = if (darkTheme) MarketPlusPalette.DarkUp else MarketPlusPalette.LightUp
    val downColor = if (darkTheme) MarketPlusPalette.DarkDown else MarketPlusPalette.LightDown
    val gridColor = if (darkTheme) MarketPlusPalette.DarkBorder else MarketPlusPalette.LightBorder

    Surface(
        modifier = modifier.semantics { contentDescription = "Interactive touch candlestick chart with ${bars.size} bars" },
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
        shape = RoundedCornerShape(12.dp)
    ) {
        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .padding(12.dp)
                .pointerInput(bars.size) {
                    detectTransformGestures { _, pan, gestureZoom, _ ->
                        zoom = (zoom * gestureZoom).coerceIn(1f, 6f)
                        panOffset = (panOffset + pan.x).coerceIn(-600f, 600f)
                    }
                }
        ) {
            val count = max(10, (bars.size / zoom).toInt()).coerceAtMost(bars.size)
            val startIdx = (bars.size - count).coerceAtLeast(0)
            val slice = bars.subList(startIdx, bars.size)
            val minLow = slice.minOf { it.low }
            val maxHigh = slice.maxOf { it.high }
            val range = (maxHigh - minLow).coerceAtLeast(1e-6)
            val stepX = size.width / slice.size.coerceAtLeast(1)

            for (g in 1..3) {
                val gy = size.height * (g / 4f)
                drawLine(gridColor, Offset(0f, gy), Offset(size.width, gy), strokeWidth = 1f)
            }

            slice.forEachIndexed { idx, b ->
                val x = idx * stepX + stepX / 2f
                val yHigh = ((maxHigh - b.high) / range * size.height).toFloat()
                val yLow = ((maxHigh - b.low) / range * size.height).toFloat()
                val yOpen = ((maxHigh - b.open) / range * size.height).toFloat()
                val yClose = ((maxHigh - b.close) / range * size.height).toFloat()
                val col: Color = if (b.close >= b.open) upColor else downColor

                drawLine(col, Offset(x, yHigh), Offset(x, yLow), strokeWidth = 2f)
                val top = min(yOpen, yClose)
                val bodyH = max(4f, kotlin.math.abs(yClose - yOpen))
                val bodyW = max(3f, stepX * 0.65f)
                drawRect(col, Offset(x - bodyW / 2f, top), Size(bodyW, bodyH))
            }

            fun drawMa(series: List<Double?>, lineCol: Color) {
                if (series.size < bars.size) return
                val maPath = Path()
                var started = false
                for (idx in slice.indices) {
                    val v = series.getOrNull(startIdx + idx) ?: continue
                    val x = idx * stepX + stepX / 2f
                    val y = ((maxHigh - v) / range * size.height).toFloat()
                    if (!started) {
                        maPath.moveTo(x, y)
                        started = true
                    } else {
                        maPath.lineTo(x, y)
                    }
                }
                if (started) drawPath(maPath, color = lineCol, style = Stroke(width = 2.4f))
            }
            drawMa(ma7, Color(0xFF0D9488))
            drawMa(ma30, Color(0xFF3455A4))
            drawMa(ma50, Color(0xFFD97706))

            // Draw Wolfe Wave Point 5 BUY (green up) / SELL (red down) triangles
            val triHalf = max(7f, stepX * 0.55f).coerceAtMost(14f)
            patterns.filter { it.signal == "BUY" || it.signal == "SELL" }.forEach { pat ->
                val relIdx = pat.barIndex - startIdx
                if (relIdx in slice.indices) {
                    val b = slice[relIdx]
                    val x = relIdx * stepX + stepX / 2f
                    val triPath = Path()
                    if (pat.signal == "BUY") {
                        val baseY = (((maxHigh - b.low) / range * size.height).toFloat() + 14f).coerceAtMost(size.height - 2f)
                        triPath.moveTo(x, baseY - triHalf * 1.4f)
                        triPath.lineTo(x - triHalf, baseY)
                        triPath.lineTo(x + triHalf, baseY)
                        triPath.close()
                        drawPath(triPath, color = Color(0xFF16A34A))
                    } else {
                        val baseY = (((maxHigh - b.high) / range * size.height).toFloat() - 14f).coerceAtLeast(2f)
                        triPath.moveTo(x, baseY + triHalf * 1.4f)
                        triPath.lineTo(x - triHalf, baseY)
                        triPath.lineTo(x + triHalf, baseY)
                        triPath.close()
                        drawPath(triPath, color = Color(0xFFDC2626))
                    }
                }
            }
        }
    }
}
