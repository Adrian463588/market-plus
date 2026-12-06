package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.*
import kotlin.math.max
import kotlin.math.min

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
) {
    var showChartSheet by remember { mutableStateOf(false) }
    var passphrase by remember { mutableStateOf("market-plus-sync") }
    var exportedJson by remember { mutableStateOf("") }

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
                            text = "SIMULATED",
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
                    NavigationBarItem(
                        selected = state.tab == tab,
                        onClick = { onSelectTab(tab) },
                        icon = {
                            Text(
                                text = label.take(2).uppercase(),
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = FontWeight.Bold
                            )
                        },
                        label = { Text(label) },
                        modifier = Modifier
                            .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
                            .semantics { contentDescription = "Navigate to $label" }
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
                Card(colors = CardDefaults.cardColors(containerColor = MarketPlusPalette.PastelRose)) {
                    Text(
                        text = err,
                        color = MarketPlusPalette.LightDown,
                        modifier = Modifier.padding(12.dp),
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }

            state.statusMessage?.let { msg ->
                Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer)) {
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
                        Text(if (state.loading) "Refreshing..." else "Refresh Authorized Public Feed")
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
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 56.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth().padding(14.dp),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Column {
                                        Text(inst.symbol, fontWeight = FontWeight.Bold)
                                        Text("${inst.venue} · ${inst.timezone}", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    Text(inst.assetClass.uppercase(), style = MaterialTheme.typography.labelMedium)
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
                            Text("Tools & OHLCV")
                        }
                    }
                    if (state.bars.isEmpty()) {
                        Card(modifier = Modifier.fillMaxWidth()) {
                            Text(
                                text = "No bars cached yet. Tap Refresh for public Crypto/FX or import an encrypted desktop bundle in Settings.",
                                modifier = Modifier.padding(16.dp)
                            )
                        }
                    } else {
                        TouchCandlestickCanvas(
                            bars = state.bars,
                            darkTheme = state.darkTheme,
                            modifier = Modifier.fillMaxWidth().weight(1f)
                        )
                    }
                }

                MobileNavTab.Research -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Deterministic Signal", fontWeight = FontWeight.Bold)
                            val sig = state.signal
                            if (sig == null) {
                                Text("Fetch or load cached bars to compute deterministic factor signal.")
                            } else {
                                Text("${sig.direction.uppercase()} (${sig.score}) · ${sig.strategyVersion}", fontWeight = FontWeight.SemiBold)
                                Text(sig.reason, style = MaterialTheme.typography.bodySmall)
                                sig.invalidationPrice?.let {
                                    Text("Invalidation: $it", color = MarketPlusPalette.LightDown, style = MaterialTheme.typography.bodySmall)
                                }
                            }
                        }
                    }
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("On-Device AI Research Assistant (Advisory)", fontWeight = FontWeight.Bold)
                            Text(
                                "Device RAM: %.1f GB · LiteRT-LM: %s".format(
                                    state.deviceRamGb,
                                    if (state.liteRtReady) "Ready" else "Grounded Deterministic Fallback"
                                ),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                            Button(
                                onClick = onExplainAi,
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text("Generate Grounded Explanation")
                            }
                            state.explanation?.let { exp ->
                                if (exp.abstain) {
                                    Text("ABSTAINED: Insufficient verified evidence.", color = MarketPlusPalette.LightDown, fontWeight = FontWeight.Bold)
                                }
                                Text(exp.thesis, style = MaterialTheme.typography.bodyMedium)
                                Text("Citations: ${exp.evidenceIds.joinToString(", ")}", style = MaterialTheme.typography.bodySmall)
                            }
                        }
                    }
                }

                MobileNavTab.Portfolio -> {
                    Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.tertiaryContainer)) {
                        Text(
                            text = MobileStrings.simulatedBanner(state.locale),
                            modifier = Modifier.fillMaxWidth().padding(12.dp),
                            fontWeight = FontWeight.Bold
                        )
                    }
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            val formattedSummary = remember(state.portfolioJson) {
                                runCatching {
                                    val obj = org.json.JSONObject(state.portfolioJson)
                                    val ccy = obj.optString("currency", "IDR")
                                    "Cash: ${obj.optString("cash", "0")} $ccy  ·  Equity: ${obj.optString("equity", "0")} $ccy  ·  Realized PnL: ${obj.optString("realized_pnl", "0")} $ccy"
                                }.getOrElse { "Simulated paper ledger ready." }
                            }
                            Text(formattedSummary, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.Medium)
                            Button(
                                onClick = onSubmitPaperBuy,
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text("Submit Simulated Paper Order")
                            }
                            OutlinedButton(
                                onClick = { onToggleKillSwitch(!state.killSwitchActive) },
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text(if (state.killSwitchActive) "Reset SIMULATED Kill Switch" else "Activate SIMULATED Kill Switch")
                            }
                        }
                    }
                }

                MobileNavTab.Settings -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                OutlinedButton(onClick = onToggleTheme, modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)) {
                                    Text(if (state.darkTheme) "Light Theme" else "Dark Theme")
                                }
                                OutlinedButton(onClick = onToggleLocale, modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)) {
                                    Text("Lang: ${state.locale.name}")
                                }
                            }
                            OutlinedTextField(
                                value = passphrase,
                                onValueChange = { passphrase = it },
                                label = { Text("Encrypted Sync Passphrase") },
                                modifier = Modifier.fillMaxWidth()
                            )
                            Button(
                                onClick = { exportedJson = onExportEncrypted(passphrase) },
                                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text("Export Encrypted Bundle (Zero Secrets)")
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
                Text("Accessible OHLCV Summary (Latest 8 Bars)", fontWeight = FontWeight.Bold)
                state.bars.takeLast(8).reversed().forEach { b ->
                    Text(
                        text = "O %.2f  H %.2f  L %.2f  C %.2f  (%s)".format(b.open, b.high, b.low, b.close, b.volumeKind),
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

            // Grid lines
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
        }
    }
}
