package com.adriansyahabidin.marketplus.ui

import android.content.res.Configuration
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.*
import kotlin.math.max
import kotlin.math.min

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun MarketPlusMobileApp(
    state: MobileUiState,
    onSelectTab: (MobileNavTab) -> Unit,
    onSelectSymbol: (String) -> Unit,
    onRefreshFeed: () -> Unit,
    onExplainAi: () -> Unit,
    onEvaluateJournal: () -> Unit,
    onAddManualPosition: (String, Double, Double, String) -> Unit,
    onCloseManualPosition: (String, Double) -> Unit,
    onTestProvider: (String) -> Unit,
    onSaveApiKey: (String, String) -> Unit,
    onToggleWatchlist: (String) -> Unit,
    onToggleWorkManager: (Boolean) -> Unit,
    onToggleTheme: () -> Unit,
    onToggleLocale: () -> Unit,
    onExportEncrypted: (String) -> String,
    onRunLiveAnalysis: (String) -> Unit,
    onRetry: () -> Unit = {},
    onSearchQueryChange: (String) -> Unit = {},
    onAssetFilterChange: (String) -> Unit = {},
    onMarketSortChange: (MobileMarketSort) -> Unit = {},
    onSelectSearchInstrument: (MobileInstrument) -> Unit = { onSelectSymbol(it.canonicalKey) },
    onSelectInterval: (String) -> Unit = {},
    onSelectRange: (String) -> Unit = {},
    onSelectChartStyle: (MobileChartStyle) -> Unit = {},
    onSelectDrawingTool: (MobileDrawingTool) -> Unit = {},
    onSelectDrawing: (String?) -> Unit = {},
    onCommitNewDrawing: (MobileDrawingTool, List<MobileDrawingAnchor>, String?) -> Unit = { _, _, _ -> },
    onUpdateDrawing: (MobileDrawing, Boolean) -> Unit = { _, _ -> },
    onDeleteDrawing: (String) -> Unit = {},
    onUndoDrawing: () -> Unit = {},
    onRedoDrawing: () -> Unit = {},
    onToggleMagnetSnap: () -> Unit = {},
    onToggleFullscreenChart: () -> Unit = {},
    onTogglePlanOnChart: () -> Unit = {},
    onRefreshNewsSentiment: () -> Unit = {},
    onEvaluateMlBaseline: () -> Unit = {},
    onSelectForecastHorizon: (Int) -> Unit = {},
    onRunForecast: (Int) -> Unit = {},
    onCommandInputChange: (String) -> Unit = {},
    onExecuteCommand: (String) -> Unit = {},
    onScoreMaturedForecasts: () -> Unit = {},
    onSelectBacktestStrategy: (String) -> Unit = {},
    onRunQuantBacktest: (String) -> Unit = {},
    onRunAiConsensus: () -> Unit = {},
    onToggleMa: () -> Unit = {},
    onToggleRsi: () -> Unit = {},
    onToggleVolume: () -> Unit = {},
    onBacktestFeeBpsChange: (String) -> Unit = {},
    onBacktestSlippageBpsChange: (String) -> Unit = {},
    onBacktestLookbackChange: (Int) -> Unit = {},
    onImportBrokerFlow: (String) -> Unit = {},
) {
    var showChartSheet by remember { mutableStateOf(false) }
    var showDrawToolsSheet by remember { mutableStateOf(false) }
    var showChartResearchDrawer by remember { mutableStateOf(false) }
    var showSymbolSearchSheet by remember { mutableStateOf(false) }
    var activeConceptHelp by remember { mutableStateOf<MobileConceptKey?>(null) }
    var fitTrigger by remember { mutableIntStateOf(0) }
    var passphrase by remember { mutableStateOf("market-plus-sync") }
    var exportedJson by remember { mutableStateOf("") }
    val cardBorder = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    val isLandscape = LocalConfiguration.current.orientation == Configuration.ORIENTATION_LANDSCAPE
    val effectiveFullscreen = state.fullscreenChart || (state.tab == MobileNavTab.Chart && isLandscape)

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing),
        topBar = {
            if (!effectiveFullscreen) {
                Surface(
                    color = MaterialTheme.colorScheme.surface,
                    tonalElevation = 0.dp,
                ) {
                    FlowRow(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        val topSym = state.selectedKey.split(":").getOrNull(1) ?: "BTCUSDT"
                        val dataStateLabel = when {
                            state.offlineMode -> "OFFLINE"
                            state.activeCachedStale() != null -> "CACHED"
                            state.activeEquity()?.idxSessionState?.contains("Closed", ignoreCase = true) == true -> "CLOSED"
                            state.activeQuote() != null -> "LIVE"
                            state.bars.isNotEmpty() -> "DELAYED"
                            else -> "READY"
                        }
                        Surface(
                            onClick = { showSymbolSearchSheet = true },
                            color = MaterialTheme.colorScheme.surface,
                            shape = RoundedCornerShape(8.dp),
                            modifier = Modifier.align(Alignment.CenterVertically)
                                .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
                                .semantics { contentDescription = "Switch symbol, currently $topSym" }
                        ) {
                            Column(modifier = Modifier.padding(horizontal = 4.dp, vertical = 2.dp)) {
                                Text(
                                    text = "Market Plus",
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.Bold,
                                    modifier = Modifier.semantics { heading() }
                                )
                                Text(
                                    text = "$topSym ▾ · Switch",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.primary
                                )
                            }
                        }
                        FlowRow(
                            modifier = Modifier.align(Alignment.CenterVertically),
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp)
                        ) {
                            Surface(
                                color = when (dataStateLabel) {
                                    "LIVE" -> MarketPlusTokens.upColor(state.darkTheme).copy(alpha = 0.16f)
                                    "CACHED", "OFFLINE" -> MarketPlusTokens.warningContainer(state.darkTheme)
                                    else -> MaterialTheme.colorScheme.surfaceVariant
                                },
                                shape = RoundedCornerShape(8.dp)
                            ) {
                                Text(
                                    text = dataStateLabel,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                                    style = MaterialTheme.typography.labelSmall,
                                    fontWeight = FontWeight.Bold
                                )
                            }
                            Surface(
                                color = MaterialTheme.colorScheme.secondaryContainer,
                                shape = RoundedCornerShape(8.dp)
                            ) {
                                Text(
                                    text = MobileStrings.analysisBadge(state.locale),
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                                    style = MaterialTheme.typography.labelSmall,
                                    fontWeight = FontWeight.Bold
                                )
                            }
                        }
                    }
                }
            }
        },
        bottomBar = {
            if (!effectiveFullscreen) {
                MarketPlusNavigation(state.tab, state.locale, onSelectTab)
            }
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .padding(padding)
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .padding(
                    start = 16.dp,
                    top = 12.dp,
                    end = 16.dp,
                    bottom = if (state.tab == MobileNavTab.Markets) 0.dp else 12.dp
                ),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            val activeErr = state.activeError()
            if (activeErr != null) {
                UiErrorBanner(
                    err = activeErr,
                    darkTheme = state.darkTheme,
                    locale = state.locale,
                    onRetry = onRetry
                )
            } else {
                state.errorMessage?.let { err ->
                    UiErrorBanner(
                        err = UiError(UiErrorKind.Unknown, "Action could not be completed", err),
                        darkTheme = state.darkTheme,
                        locale = state.locale,
                        onRetry = onRetry
                    )
                }
            }

            if (!effectiveFullscreen) {
                state.activeCachedStale()?.let { staleTxt ->
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MarketPlusTokens.warningContainer(state.darkTheme)),
                        border = cardBorder
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = staleTxt,
                                modifier = Modifier.weight(1f),
                                style = MaterialTheme.typography.bodySmall
                            )
                            TextButton(onClick = onRefreshFeed, modifier = Modifier.defaultMinSize(minHeight = 48.dp)) {
                                Text("Refresh")
                            }
                        }
                    }
                }

                if (state.tab != MobileNavTab.Research) {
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
                }
            }

            when (state.tab) {
                MobileNavTab.Markets -> {
                    val sourceList = state.catalogRows()
                    PullToRefreshBox(
                        isRefreshing = state.loading,
                        onRefresh = onRefreshFeed,
                        modifier = Modifier.weight(1f)
                    ) {
                        LazyColumn(
                            modifier = Modifier.fillMaxSize(),
                            contentPadding = PaddingValues(bottom = 12.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                        item(key = "market-controls") {
                            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                                OutlinedTextField(
                                    value = state.searchQuery,
                                    onValueChange = onSearchQueryChange,
                                    label = { Text("Search any symbol (IDX, Crypto, FX)") },
                                    placeholder = { Text("BMRI, SOLUSDT, XRPUSDT, AUDJPY, IHSG...") },
                                    singleLine = true,
                                    modifier = Modifier.fillMaxWidth()
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    listOf(
                                        "all" to "All",
                                        "watchlist" to "Watchlist",
                                        "equity" to "IDX",
                                        "crypto" to "Crypto",
                                        "fx" to "FX"
                                    ).forEach { (id, lbl) ->
                                        FilterChip(
                                            selected = state.assetFilter == id,
                                            onClick = { onAssetFilterChange(id) },
                                            label = { Text(lbl) },
                                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                        )
                                    }
                                }
                                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    Button(
                                        onClick = onRefreshFeed,
                                        modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)
                                    ) {
                                        Text(if (state.loading) "Updating..." else if (state.searching) "Searching..." else "Refresh")
                                    }
                                    OutlinedButton(
                                        onClick = { showSymbolSearchSheet = true },
                                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                    ) {
                                        Text("+ Symbol")
                                    }
                                }
                                Row(
                                    modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    MobileMarketSort.entries.forEach { sortOpt ->
                                        FilterChip(
                                            selected = state.marketSort == sortOpt,
                                            onClick = { onMarketSortChange(sortOpt) },
                                            label = { Text("Sort: ${sortOpt.label}") },
                                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                        )
                                    }
                                }
                                CatalogStatus(state, sourceList.isEmpty(), onSearchQueryChange)
                            }
                        }
                        items(sourceList, key = { it.canonicalKey }) { inst ->
                            val selected = inst.canonicalKey == state.selectedKey
                            val cachedQuote = state.quoteByKey[inst.canonicalKey]
                            Card(
                                onClick = {
                                    onSelectSearchInstrument(inst)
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
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            (if (state.watchlistKeys.contains(inst.canonicalKey)) "★ " else "") + inst.symbol,
                                            fontWeight = FontWeight.Bold
                                        )
                                        Text(
                                            "${inst.name} · ${inst.venue}",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis
                                        )
                                    }
                                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                        Column(horizontalAlignment = Alignment.End) {
                                            Text(
                                                cachedQuote?.let { q ->
                                                    val fmt = when {
                                                        inst.quoteCurrency.equals("IDR", true) -> "%,.0f"
                                                        q.price >= 1000.0 -> "%,.2f"
                                                        q.price >= 1.0 -> "%.2f"
                                                        q.price >= 0.01 -> "%.4f"
                                                        else -> "%.5f"
                                                    }
                                                    if (inst.quoteCurrency.equals("IDR", true)) "${fmt.format(q.price)} IDR" else fmt.format(q.price)
                                                } ?: inst.assetClass.replaceFirstChar { it.uppercase() },
                                                style = MarketPlusTokens.tabular(MaterialTheme.typography.labelMedium),
                                                fontWeight = FontWeight.SemiBold,
                                                color = MaterialTheme.colorScheme.primary
                                            )
                                            cachedQuote?.changePct24h?.let { ch ->
                                                Text(
                                                    "%s%.2f%% · %s".format(if (ch >= 0) "▲ +" else "▼ ", ch, cachedQuote.marketState),
                                                    style = MaterialTheme.typography.labelSmall,
                                                    color = if (ch >= 0) MarketPlusTokens.upColor(state.darkTheme) else MarketPlusTokens.downColor(state.darkTheme)
                                                )
                                            } ?: cachedQuote?.let { q ->
                                                Text(
                                                    q.marketState,
                                                    style = MaterialTheme.typography.labelSmall,
                                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                                )
                                            }
                                        }
                                        TextButton(
                                            onClick = { onToggleWatchlist(inst.canonicalKey) },
                                            modifier = Modifier
                                                .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
                                                .semantics {
                                                    contentDescription = if (state.watchlistKeys.contains(inst.canonicalKey)) {
                                                        "Remove ${inst.symbol} from watchlist"
                                                    } else {
                                                        "Add ${inst.symbol} to watchlist"
                                                    }
                                                }
                                        ) {
                                            Text(if (state.watchlistKeys.contains(inst.canonicalKey)) "★" else "☆")
                                        }
                                    }
                                }
                            }
                        }
                        }
                    }
                }

                MobileNavTab.Chart -> {
                    val activeSym = state.selectedKey.split(":").getOrNull(1) ?: "BTCUSDT"
                    val activeInst = state.instruments.firstOrNull { it.canonicalKey == state.selectedKey }
                        ?: state.searchResults.firstOrNull { it.canonicalKey == state.selectedKey }
                    val activeQuote = state.activeQuote()
                    val lastPrice = activeQuote?.price ?: state.bars.lastOrNull()?.close
                    val activeDrawings = state.activeDrawings()
                    val selectedDrawing = activeDrawings.firstOrNull { it.id == state.selectedDrawingId }

                    // Compact Quote Header
                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        color = MaterialTheme.colorScheme.surface,
                        shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                        border = cardBorder
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = "$activeSym${activeInst?.let { " · ${it.name}" } ?: ""}",
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                                Text(
                                    text = "${activeInst?.venue ?: state.selectedKey.substringBefore(":")} · ${activeQuote?.marketState ?: (state.bars.lastOrNull()?.providerId ?: "Cached")}",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                            if (lastPrice != null) {
                                val isIdr = activeInst?.quoteCurrency.equals("IDR", true) || (activeSym.length == 4 && state.selectedKey.startsWith("IDX:"))
                                Column(horizontalAlignment = Alignment.End) {
                                    Text(
                                        text = when {
                                            isIdr -> "%,.0f IDR".format(lastPrice)
                                            lastPrice >= 1000 -> "%,.2f".format(lastPrice)
                                            else -> "%.4f".format(lastPrice)
                                        },
                                        style = MarketPlusTokens.tabular(MaterialTheme.typography.titleMedium),
                                        fontWeight = FontWeight.Bold
                                    )
                                    activeQuote?.changePct24h?.let { ch ->
                                        Text(
                                            text = "%s%.2f%%".format(if (ch >= 0) "▲ +" else "▼ ", ch),
                                            style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                                            color = if (ch >= 0) MarketPlusTokens.upColor(state.darkTheme) else MarketPlusTokens.downColor(state.darkTheme)
                                        )
                                    }
                                }
                            }
                            TextButton(
                                onClick = { onToggleWatchlist(state.selectedKey) },
                                modifier = Modifier
                                    .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
                                    .semantics {
                                        contentDescription = if (state.watchlistKeys.contains(state.selectedKey)) {
                                            "Remove $activeSym from watchlist"
                                        } else {
                                            "Add $activeSym to watchlist"
                                        }
                                    }
                            ) {
                                Text(if (state.watchlistKeys.contains(state.selectedKey)) "★" else "☆")
                            }
                        }
                    }

                    // Scrollable Timeframe Strip (1m..1M including 30m)
                    if (!effectiveFullscreen) {
                        Row(
                            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(4.dp)
                        ) {
                            listOf("1m", "5m", "15m", "30m", "1h", "4h", "1d", "1w", "1M").forEach { iv ->
                                FilterChip(
                                    selected = state.interval == iv,
                                    onClick = { onSelectInterval(iv) },
                                    label = { Text(iv) },
                                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                )
                            }
                        }
                    }

                    // Active Draw Mode Banner or Selected Drawing Strip
                    if (state.activeTool != MobileDrawingTool.NONE) {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            color = MaterialTheme.colorScheme.primaryContainer,
                            shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 4.dp),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(
                                    text = "Draw: ${state.activeTool.label} (Drag or tap)",
                                    style = MaterialTheme.typography.labelMedium,
                                    fontWeight = FontWeight.SemiBold,
                                    modifier = Modifier.weight(1f)
                                )
                                TextButton(
                                    onClick = { onSelectDrawingTool(MobileDrawingTool.NONE) },
                                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Done")
                                }
                            }
                        }
                    } else if (selectedDrawing != null) {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            color = MaterialTheme.colorScheme.surfaceVariant,
                            shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 2.dp),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(
                                    text = "${selectedDrawing.drawingType}${if (selectedDrawing.locked) " (Locked)" else ""}${if (selectedDrawing.hidden) " (Hidden)" else ""}",
                                    style = MaterialTheme.typography.labelSmall,
                                    modifier = Modifier.weight(1f)
                                )
                                TextButton(
                                    onClick = {
                                        onUpdateDrawing(
                                            selectedDrawing.copy(hidden = !selectedDrawing.hidden, revision = selectedDrawing.revision + 1),
                                            true
                                        )
                                    },
                                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                ) { Text(if (selectedDrawing.hidden) "Show" else "Hide") }
                                TextButton(
                                    onClick = {
                                        onUpdateDrawing(
                                            selectedDrawing.copy(locked = !selectedDrawing.locked, revision = selectedDrawing.revision + 1),
                                            true
                                        )
                                    },
                                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                ) { Text(if (selectedDrawing.locked) "Unlock" else "Lock") }
                                TextButton(
                                    onClick = { onDeleteDrawing(selectedDrawing.id) },
                                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                ) { Text("Delete") }
                            }
                        }
                    }

                    if (state.bars.isEmpty()) {
                        Card(
                            modifier = Modifier.fillMaxWidth().weight(1f),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(
                                modifier = Modifier.fillMaxSize().padding(16.dp),
                                verticalArrangement = Arrangement.Center,
                                horizontalAlignment = Alignment.CenterHorizontally
                            ) {
                                Text(
                                    text = if (state.loading) "Fetching live history for $activeSym..." else "No price history saved yet for $activeSym (${state.interval}). Tap Refresh.",
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                                Spacer(modifier = Modifier.height(10.dp))
                                Button(
                                    onClick = onRefreshFeed,
                                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                ) { Text("Refresh") }
                            }
                        }
                    } else {
                        val chartPlanLevels = if (state.showPlanOnChart) {
                            val eq = state.activeEquity()
                            val cr = state.activeCrypto()
                            val fx = state.activeForex()
                            when {
                                eq != null -> listOf(
                                    Triple(if (eq.isWatchOnly) "Watch Low" else "Entry", eq.entryLow, Color(0xFF3B82F6)),
                                    Triple("SL", eq.stopLoss, Color(0xFFDC2626)),
                                    Triple("TP1", eq.target1, Color(0xFF16A34A)),
                                    Triple("TP2", eq.target2, Color(0xFF15803D)),
                                )
                                cr != null -> listOf(
                                    Triple("SL", cr.stopLoss, Color(0xFFDC2626)),
                                    Triple("TP1", cr.tp1, Color(0xFF16A34A)),
                                    Triple("TP2", cr.tp2, Color(0xFF15803D)),
                                )
                                fx != null -> listOf(
                                    Triple(if (fx.isWatchOnly) "Watch" else "Entry", fx.entryPrice, Color(0xFF3B82F6)),
                                    Triple("SL", fx.stopLoss, Color(0xFFDC2626)),
                                    Triple("TP1", fx.tp1, Color(0xFF16A34A)),
                                    Triple("TP2", fx.tp2, Color(0xFF15803D)),
                                )
                                else -> emptyList()
                            }
                        } else emptyList()
                        InteractiveChartCanvas(
                            bars = state.bars,
                            interval = state.interval,
                            chartStyle = state.chartStyle,
                            chartKey = state.selectedKey,
                            ma7 = state.ma7,
                            ma20 = state.ma20,
                            ma30 = state.ma30,
                            ma45 = state.ma45,
                            ma50 = state.ma50,
                            rsi14 = state.rsi14,
                            showMa = state.showMa,
                            showRsi = state.showRsi,
                            showVolume = state.showVolume,
                            planLevels = chartPlanLevels,
                            patterns = state.patterns,
                            drawings = activeDrawings,
                            activeTool = state.activeTool,
                            selectedDrawingId = state.selectedDrawingId,
                            magnetSnap = state.magnetSnap,
                            fitTrigger = fitTrigger,
                            darkTheme = state.darkTheme,
                            modifier = Modifier.fillMaxWidth().weight(1f).defaultMinSize(minHeight = 200.dp),
                            onSelectDrawing = onSelectDrawing,
                            onCommitNewDrawing = onCommitNewDrawing,
                            onUpdateDrawing = onUpdateDrawing
                        )
                    }

                    // Independent Range Selector (1D..All)
                    if (!effectiveFullscreen) {
                        Row(
                            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(4.dp)
                        ) {
                            listOf("1D", "5D", "1M", "3M", "6M", "1Y", "All").forEach { rc ->
                                FilterChip(
                                    selected = state.rangeCode == rc,
                                    onClick = { onSelectRange(rc) },
                                    label = { Text(rc) },
                                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                )
                            }
                        }
                    }

                    // Compact Chart Action Row
                    Row(
                        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        OutlinedButton(
                            onClick = { showDrawToolsSheet = true },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text("Draw (${activeDrawings.size})")
                        }
                        OutlinedButton(
                            onClick = {
                                val nextStyle = when (state.chartStyle) {
                                    MobileChartStyle.CANDLES -> MobileChartStyle.OHLC
                                    MobileChartStyle.OHLC -> MobileChartStyle.LINE
                                    MobileChartStyle.LINE -> MobileChartStyle.CANDLES
                                }
                                onSelectChartStyle(nextStyle)
                            },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text(state.chartStyle.label)
                        }
                        OutlinedButton(
                            onClick = { fitTrigger += 1 },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text("Fit")
                        }
                        if (effectiveFullscreen) {
                            OutlinedButton(
                                onClick = { onSelectTab(MobileNavTab.Markets) },
                                modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                            ) {
                                Text("Markets")
                            }
                        }
                        OutlinedButton(
                            onClick = onToggleFullscreenChart,
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text(if (state.fullscreenChart) "Exit Full" else "Expand")
                        }
                        OutlinedButton(
                            onClick = onRefreshFeed,
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text("Refresh")
                        }
                        OutlinedButton(
                            onClick = { showChartSheet = true },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text("Table")
                        }
                        FilterChip(
                            selected = state.showMa,
                            onClick = onToggleMa,
                            label = { Text("MA") },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        )
                        FilterChip(
                            selected = state.showRsi,
                            onClick = onToggleRsi,
                            label = { Text("RSI") },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        )
                        FilterChip(
                            selected = state.showVolume,
                            onClick = onToggleVolume,
                            label = { Text("Vol") },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        )
                        if (state.activeEquity() != null || state.activeCrypto() != null || state.activeForex() != null) {
                            FilterChip(
                                selected = state.showPlanOnChart,
                                onClick = onTogglePlanOnChart,
                                label = { Text("Plan") },
                                modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                            )
                        }
                    }

                    // Collapsible Contextual Research Summary synced strictly to active symbol
                    if (!effectiveFullscreen) {
                        val activeSig = state.activeSignal()
                        Surface(
                            onClick = { showChartResearchDrawer = !showChartResearchDrawer },
                            color = MaterialTheme.colorScheme.surface,
                            shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                            border = cardBorder,
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Column(modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp)) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(
                                        text = "Research · $activeSym${activeSig?.let { " · ${it.direction.uppercase()} (${it.score})" } ?: ""}",
                                        style = MaterialTheme.typography.labelMedium,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                    Text(if (showChartResearchDrawer) "Hide" else "Open")
                                }
                                if (showChartResearchDrawer) {
                                    Spacer(modifier = Modifier.height(6.dp))
                                    Text(
                                        text = activeSig?.let { MobileStrings.humanizeStrategyReason(it.reason) }
                                            ?: "Open Research to inspect quantitative signals and market flow for $activeSym.",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                    Spacer(modifier = Modifier.height(6.dp))
                                    TextButton(
                                        onClick = { onSelectTab(MobileNavTab.Research) },
                                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                    ) {
                                        Text("Open Full Research")
                                    }
                                }
                            }
                        }
                    }
                }

                MobileNavTab.Research -> {
                    val scrollState = rememberScrollState()
                    val activeSym = state.selectedKey.split(":").getOrNull(1) ?: "BTCUSDT"
                    val activeVenue = state.selectedKey.split(":").getOrNull(0) ?: ""
                    var showGlossary by remember { mutableStateOf(false) }
                    var showDetails by remember(state.selectedKey) { mutableStateOf(false) }
                    val upCol = MarketPlusTokens.upColor(state.darkTheme)
                    val downCol = MarketPlusTokens.downColor(state.darkTheme)
                    val uriHandler = LocalUriHandler.current

                    PullToRefreshBox(
                        isRefreshing = state.liveBusy,
                        onRefresh = { onRunLiveAnalysis(state.selectedKey) },
                        modifier = Modifier.weight(1f)
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .verticalScroll(scrollState),
                            verticalArrangement = Arrangement.spacedBy(MarketPlusTokens.Space3)
                        ) {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            color = MaterialTheme.colorScheme.surface,
                            shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                            border = cardBorder
                        ) {
                            Column(
                                modifier = Modifier.padding(MarketPlusTokens.Space3),
                                verticalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(MobileStrings.researchHeading(state.locale), style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold, modifier = Modifier.semantics { heading() })
                                        state.activeStatus()?.let { fresh ->
                                            Text(fresh, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        }
                                    }
                                    OutlinedButton(
                                        onClick = { showSymbolSearchSheet = true },
                                        enabled = !state.liveBusy,
                                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                    ) {
                                        Text("$activeSym · $activeVenue ▾", maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    }
                                }
                                Button(
                                    onClick = { onRunLiveAnalysis(state.selectedKey) },
                                    enabled = !state.liveBusy,
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text(MobileStrings.analyzeAction(activeSym, state.liveBusy, state.locale))
                                }
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    OutlinedTextField(
                                        value = state.commandInput,
                                        onValueChange = onCommandInputChange,
                                        singleLine = true,
                                        label = { Text("Command (e.g. $activeSym FC 20, BT, BRIEF)") },
                                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                                        keyboardActions = KeyboardActions(onGo = { onExecuteCommand(state.commandInput) }),
                                        modifier = Modifier.weight(1f)
                                    )
                                    OutlinedButton(
                                        onClick = { onExecuteCommand(state.commandInput) },
                                        enabled = state.commandInput.isNotBlank() && !state.liveBusy,
                                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                    ) {
                                        Text("Go")
                                    }
                                }
                            }
                        }

                        state.journalTrackRecord?.let { tr ->
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                color = MaterialTheme.colorScheme.surface,
                                shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                                border = cardBorder
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(
                                        text = "Journal: ${tr.totalLogged} logged · ${tr.wins}W/${tr.losses}L · " +
                                            "Hit ${tr.hitRatePct?.let { "%.0f%%".format(it) } ?: "N/A"}",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        modifier = Modifier.weight(1f)
                                    )
                                    TextButton(
                                        onClick = { onSelectTab(MobileNavTab.Journal) },
                                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                    ) {
                                        Text("Journal")
                                    }
                                }
                            }
                        }

                        val activeEq = state.activeEquity()
                        val activeCr = state.activeCrypto()
                        val activeFx = state.activeForex()
                        val activeSig = state.activeSignal()

                        if (state.liveBusy) {
                            ResearchLoadingSkeleton()
                        } else if (activeEq != null) {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                color = MaterialTheme.colorScheme.surface,
                                shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                                border = cardBorder
                            ) {
                                Column(modifier = Modifier.padding(MarketPlusTokens.Space4), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text("${activeEq.symbol} · ${formatWholeNumber(activeEq.latestClose)} IDR", style = MarketPlusTokens.tabular(MaterialTheme.typography.titleMedium), fontWeight = FontWeight.Bold)
                                            Text(
                                                "As of ${activeEq.asOfDate} · ${activeEq.priceSource.ifBlank { "Yahoo Finance" }}" +
                                                    (activeEq.idxSessionState?.let { " · $it" } ?: ""),
                                                style = MaterialTheme.typography.labelSmall,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant
                                            )
                                        }
                                        VerdictBadge("${activeEq.signal} · %.0f%%".format(activeEq.confidence * 100.0), activeEq.signal, state.darkTheme)
                                    }
                                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                                    Text(
                                        text = if (activeEq.isWatchOnly) "2. Watch Levels (Wait for Confirmation)" else "2. Trade Plan",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                    Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        MetricTile(if (activeEq.isWatchOnly) "Watch Zone" else "Entry Zone", "${formatWholeNumber(activeEq.entryLow)}–${formatWholeNumber(activeEq.entryHigh)}", Modifier.weight(1f).fillMaxHeight())
                                        MetricTile("Stop-Loss (SL)", formatWholeNumber(activeEq.stopLoss), Modifier.weight(1f).fillMaxHeight(), valueColor = downCol)
                                    }
                                    Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        MetricTile("Target 1 (TP1)", "${formatWholeNumber(activeEq.target1)} (%.2fR)".format(activeEq.rr1), Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                        MetricTile("Target 2 (TP2)", "${formatWholeNumber(activeEq.target2)} (%.2fR)".format(activeEq.rr2), Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                    }
                                    activeSig?.let {
                                        Text("3. Key Driver: ${MobileStrings.humanizeStrategyReason(it.reason)}", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Surface(color = MaterialTheme.colorScheme.surfaceVariant, shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)) {
                                            Text("Fundamental: ${activeEq.rating} (%.0f/100)".format(activeEq.ratingScore), modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp), style = MaterialTheme.typography.labelSmall)
                                        }
                                        Surface(color = MaterialTheme.colorScheme.surfaceVariant, shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)) {
                                            Text("Technical: ${activeEq.signal}", modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp), style = MaterialTheme.typography.labelSmall)
                                        }
                                    }
                                    if (!activeEq.rating.equals(activeEq.signal, ignoreCase = true) && !activeEq.signal.equals("Hold", true)) {
                                        Surface(color = MarketPlusTokens.warningContainer(state.darkTheme), shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)) {
                                            Text("Context: ${MobileStrings.mixedSignalsCallout(state.locale)}", modifier = Modifier.fillMaxWidth().padding(8.dp), style = MaterialTheme.typography.bodySmall)
                                        }
                                    }
                                    activeEq.warnings.forEach { w ->
                                        Surface(color = MarketPlusTokens.warningContainer(state.darkTheme), shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)) {
                                            Text("Warning: $w", modifier = Modifier.fillMaxWidth().padding(8.dp), style = MaterialTheme.typography.bodySmall)
                                        }
                                    }
                                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        TextButton(onClick = { showDetails = !showDetails }, modifier = Modifier.defaultMinSize(minHeight = 48.dp)) {
                                            Text(MobileStrings.supportingMetrics(showDetails, state.locale))
                                        }
                                        TextButton(onClick = { showGlossary = !showGlossary }, modifier = Modifier.defaultMinSize(minHeight = 48.dp)) {
                                            Text("SL / TP / R?")
                                        }
                                        ConceptHelpChipButton(MobileConceptKey.RSI) { activeConceptHelp = it }
                                        ConceptHelpChipButton(MobileConceptKey.BROKER_SUMMARY) { activeConceptHelp = it }
                                    }
                                    if (showGlossary) {
                                        Text(MobileStrings.jargonGloss(state.locale), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    if (showDetails) {
                                        Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                            MetricTile("P/E Ratio", activeEq.peRatio?.let { "%.2fx".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                                            MetricTile("P/B Ratio", activeEq.pbRatio?.let { "%.2fx".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                                            MetricTile("ROE", activeEq.roePct?.let { "%.1f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                                            MetricTile("Net Margin", activeEq.netMarginPct?.let { "%.1f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                                        }
                                        Text(activeEq.indicatorsSummary, style = MarketPlusTokens.tabular(MaterialTheme.typography.bodySmall), color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                }
                            }
                        } else if (activeCr != null) {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                color = MaterialTheme.colorScheme.surface,
                                shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                                border = cardBorder
                            ) {
                                Column(modifier = Modifier.padding(MarketPlusTokens.Space4), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text("${activeCr.symbol} · %.2f USDT".format(activeCr.spotPrice), style = MarketPlusTokens.tabular(MaterialTheme.typography.titleMedium), fontWeight = FontWeight.Bold)
                                            Text("${activeCr.spotVenue.ifBlank { "Spot" }} · ${activeCr.wyckoffPhase}", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        }
                                        VerdictBadge(activeCr.direction, activeCr.direction, state.darkTheme)
                                    }
                                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                                    Text(
                                        text = if (activeCr.isWatchOnly) "2. Watch Levels (Wait for Confirmation)" else "2. Trade Plan",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                    Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        MetricTile(if (activeCr.isWatchOnly) "Watch Zone" else "Entry Zone", activeCr.entryRange, Modifier.weight(1f).fillMaxHeight())
                                        MetricTile("Stop-Loss (SL)", "%.2f".format(activeCr.stopLoss), Modifier.weight(1f).fillMaxHeight(), valueColor = downCol)
                                    }
                                    Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        MetricTile("TP1 / TP2", "%.2f / %.2f".format(activeCr.tp1, activeCr.tp2), Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                        MetricTile("Reward Ratio", activeCr.rrSummary, Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                    }
                                    activeSig?.let {
                                        Text("3. Key Driver: ${MobileStrings.humanizeStrategyReason(it.reason)}", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    activeCr.warnings.forEach { w ->
                                        Surface(color = MarketPlusTokens.warningContainer(state.darkTheme), shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)) {
                                            Text("Warning: $w", modifier = Modifier.fillMaxWidth().padding(8.dp), style = MaterialTheme.typography.bodySmall)
                                        }
                                    }
                                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        TextButton(onClick = { showDetails = !showDetails }, modifier = Modifier.defaultMinSize(minHeight = 48.dp)) {
                                            Text(MobileStrings.supportingMetrics(showDetails, state.locale))
                                        }
                                        TextButton(onClick = { showGlossary = !showGlossary }, modifier = Modifier.defaultMinSize(minHeight = 48.dp)) {
                                            Text("SL / TP / R?")
                                        }
                                        ConceptHelpChipButton(MobileConceptKey.CVD) { activeConceptHelp = it }
                                    }
                                    if (showGlossary) {
                                        Text(MobileStrings.jargonGloss(state.locale), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    if (showDetails) {
                                        Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                            val cvdText = activeCr.cvdNet?.let { "${formatCompactNumber(it)} (${activeCr.cvdBias})" } ?: "Unavailable"
                                            MetricTile("Spot CVD (${activeCr.tradeCount}t)", cvdText, Modifier.weight(1.2f).fillMaxHeight())
                                            MetricTile("Spread", "%.2f bps".format(activeCr.spreadBps), Modifier.weight(0.9f).fillMaxHeight())
                                            MetricTile("Order Book", "%+.1f%%".format(activeCr.obImbalancePct), Modifier.weight(0.9f).fillMaxHeight())
                                        }
                                        Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                            MetricTile("VAL", "%.2f".format(activeCr.valPrice), Modifier.weight(1f).fillMaxHeight())
                                            MetricTile("POC", "%.2f".format(activeCr.pocPrice), Modifier.weight(1f).fillMaxHeight())
                                            MetricTile("VAH", "%.2f".format(activeCr.vahPrice), Modifier.weight(1f).fillMaxHeight())
                                        }
                                        activeCr.openInterest?.let { oi ->
                                            Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                                MetricTile("Perp OI", "${formatCompactNumber(oi)} (%+.2f%%)".format(activeCr.oiDeltaPct ?: 0.0), Modifier.weight(1f).fillMaxHeight())
                                                MetricTile("Funding Rate", "%+.4f%%".format(activeCr.fundingPct ?: 0.0), Modifier.weight(1f).fillMaxHeight())
                                            }
                                        }
                                        Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                            MetricTile("Accumulation Zone", activeCr.accRange, Modifier.weight(1f).fillMaxHeight(), valueColor = upCol, containerColor = upCol.copy(alpha = 0.08f))
                                            MetricTile("Distribution Zone", activeCr.distRange, Modifier.weight(1f).fillMaxHeight(), valueColor = downCol, containerColor = downCol.copy(alpha = 0.08f))
                                        }
                                    }
                                }
                            }
                        } else if (activeFx != null) {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                color = MaterialTheme.colorScheme.surface,
                                shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                                border = cardBorder
                            ) {
                                Column(modifier = Modifier.padding(MarketPlusTokens.Space4), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        val digits = if (activeFx.pair.contains("JPY")) 3 else 5
                                        val fmt = "%.${digits}f"
                                        val spreadNote = activeFx.observedSpreadPips?.let { "Spread %.1f pips (obs)".format(it) } ?: "Spread N/A on public M5"
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text("${activeFx.pair} M5 · $fmt".format(activeFx.lastClose), style = MarketPlusTokens.tabular(MaterialTheme.typography.titleMedium), fontWeight = FontWeight.Bold)
                                            Text("${activeFx.source.ifBlank { "FX M5" }} · $spreadNote", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        }
                                        VerdictBadge("${activeFx.direction} · %.0f%%".format(activeFx.confidence * 100.0), activeFx.direction, state.darkTheme)
                                    }
                                    activeSig?.let {
                                        Text(MobileStrings.humanizeStrategyReason(it.reason), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                                    val digits = if (activeFx.pair.contains("JPY")) 3 else 5
                                    val fmt = "%.${digits}f"
                                    Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        MetricTile("Entry", fmt.format(activeFx.entryPrice), Modifier.weight(1f).fillMaxHeight())
                                        MetricTile("Stop-Loss (SL)", "$fmt (%.1fp)".format(activeFx.stopLoss, activeFx.stopPips), Modifier.weight(1f).fillMaxHeight(), valueColor = downCol)
                                    }
                                    Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        MetricTile("Target 1 (TP1)", "$fmt (+%.1fp)".format(activeFx.tp1, activeFx.tp1Pips), Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                        MetricTile("Target 2 (TP2)", "$fmt (+%.1fp)".format(activeFx.tp2, activeFx.tp2Pips), Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                    }
                                    TextButton(onClick = { showDetails = !showDetails }, modifier = Modifier.defaultMinSize(minHeight = 48.dp)) {
                                        Text(MobileStrings.supportingMetrics(showDetails, state.locale))
                                    }
                                    if (showDetails) {
                                        Text(activeFx.indicatorsSummary, style = MarketPlusTokens.tabular(MaterialTheme.typography.bodySmall), color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        MetricTile("M5 Walk-Forward Replay", activeFx.replaySummary, Modifier.fillMaxWidth())
                                    }
                                }
                            }
                        } else if (activeErr == null) {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f),
                                shape = RoundedCornerShape(MarketPlusTokens.RadiusMd)
                            ) {
                                Column(modifier = Modifier.padding(MarketPlusTokens.Space4), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    Text(MobileStrings.emptyResearchTitle(activeSym, state.locale), fontWeight = FontWeight.SemiBold)
                                    Text(MobileStrings.emptyResearchBody(state.locale), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }

                        if (activeSig != null && activeEq == null && activeCr == null && activeFx == null) {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                color = MaterialTheme.colorScheme.surface,
                                shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                                border = cardBorder
                            ) {
                                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                    Text("Technical Signal", fontWeight = FontWeight.Bold)
                                    VerdictBadge("${activeSig.direction.uppercase()} · Score ${activeSig.score}", activeSig.direction, state.darkTheme)
                                    Text(MobileStrings.humanizeStrategyReason(activeSig.reason), style = MaterialTheme.typography.bodySmall)
                                    activeSig.invalidationPrice?.let {
                                        Text("Invalidation: $it", color = downCol, style = MaterialTheme.typography.bodySmall)
                                    }
                                }
                            }
                        }

                        if (!state.liveBusy && (state.selectedKey.contains(":equity:") || activeEq != null)) {
                            IdxIntelligenceCard(
                                symbol = activeSym,
                                equity = activeEq,
                                fundamentals = state.activeFundamentals().firstOrNull(),
                                brokerFlow = state.brokerFlowByKey[state.selectedKey],
                                upCol = upCol,
                                downCol = downCol,
                                darkTheme = state.darkTheme,
                                cardBorder = cardBorder,
                                onImportBrokerFlow = onImportBrokerFlow,
                            )
                        }

                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            color = MaterialTheme.colorScheme.surface,
                            shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Signal Breakdown", fontWeight = FontWeight.Bold)
                                Text(
                                    MobileStrings.signalBriefSubtitle(state.locale),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                                OutlinedButton(
                                    onClick = onExplainAi,
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Generate Signal Breakdown")
                                }
                                state.explanation?.let { exp ->
                                    if (exp.abstain) {
                                        Text("Insufficient verified data to summarize.", color = downCol, fontWeight = FontWeight.Bold)
                                    }
                                    Text(exp.thesis, style = MaterialTheme.typography.bodyMedium)
                                    Text("Sources: ${exp.evidenceIds.joinToString(", ")}", style = MaterialTheme.typography.bodySmall)
                                }
                            }
                        }

                        val activeNews = state.activeNews()
                        val sentimentSummary = remember(activeNews) { MobileSentimentCalculator.summarize(activeNews) }
                        val overallSentLabel = when {
                            sentimentSummary.avgScore == null -> "Neutral"
                            sentimentSummary.avgScore!! > 0.10 -> "Bullish"
                            sentimentSummary.avgScore!! < -0.10 -> "Bearish"
                            else -> "Neutral"
                        }
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            color = MaterialTheme.colorScheme.surface,
                            shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text("News & Sentiment ($activeSym)", fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
                                    if (sentimentSummary.total > 0) {
                                        VerdictBadge(overallSentLabel, overallSentLabel, state.darkTheme)
                                    }
                                    ConceptHelpChipButton(MobileConceptKey.SENTIMENT) { activeConceptHelp = it }
                                }
                                if (sentimentSummary.total > 0) {
                                    val totalI = sentimentSummary.total.coerceAtLeast(1)
                                    val bullPct = (sentimentSummary.bullishCount * 100) / totalI
                                    val neutPct = (sentimentSummary.neutralCount * 100) / totalI
                                    val bearPct = (100 - bullPct - neutPct).coerceAtLeast(0)
                                    val bullW = sentimentSummary.bullishCount.toFloat() / totalI.toFloat()
                                    val neutW = sentimentSummary.neutralCount.toFloat() / totalI.toFloat()
                                    val bearW = sentimentSummary.bearishCount.toFloat() / totalI.toFloat()
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .height(8.dp)
                                            .background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(999.dp))
                                    ) {
                                        if (bullW > 0f) Box(Modifier.weight(bullW).fillMaxHeight().background(upCol))
                                        if (neutW > 0f) Box(Modifier.weight(neutW).fillMaxHeight().background(MaterialTheme.colorScheme.outline))
                                        if (bearW > 0f) Box(Modifier.weight(bearW).fillMaxHeight().background(downCol))
                                    }
                                    Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        MetricTile("Bullish", "${sentimentSummary.bullishCount} ($bullPct%)", Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                        MetricTile("Neutral", "${sentimentSummary.neutralCount} ($neutPct%)", Modifier.weight(1f).fillMaxHeight())
                                        MetricTile("Bearish", "${sentimentSummary.bearishCount} ($bearPct%)", Modifier.weight(1f).fillMaxHeight(), valueColor = downCol)
                                    }
                                    if (sentimentSummary.drivers.isNotEmpty()) {
                                        Text(
                                            text = "Catalysts: ${sentimentSummary.drivers.joinToString(" · ")}",
                                            style = MaterialTheme.typography.labelSmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant
                                        )
                                    }
                                }
                                OutlinedButton(
                                    onClick = onRefreshNewsSentiment,
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Refresh News")
                                }
                                if (activeNews.isEmpty()) {
                                    Text(
                                        "No matching public RSS headlines stored yet — abstaining from news sentiment.",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                } else {
                                    activeNews.take(6).forEach { item ->
                                        val canOpen = item.sourceUrl.startsWith("https://") || item.sourceUrl.startsWith("http://")
                                        HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                                        Column(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .then(
                                                    if (canOpen) {
                                                        Modifier
                                                            .defaultMinSize(minHeight = 48.dp)
                                                            .clickable { runCatching { uriHandler.openUri(item.sourceUrl) } }
                                                            .padding(vertical = 4.dp)
                                                    } else {
                                                        Modifier.padding(vertical = 4.dp)
                                                    }
                                                ),
                                            verticalArrangement = Arrangement.spacedBy(2.dp)
                                        ) {
                                            Text(item.title, style = MaterialTheme.typography.bodySmall, fontWeight = FontWeight.SemiBold)
                                            val dateStr = runCatching { java.time.Instant.ofEpochMilli(item.publishedTs).toString().take(16).replace('T', ' ') }.getOrDefault("")
                                            val scoreLabel = item.score?.let { "%+.2f".format(it) } ?: "N/A"
                                            Text(
                                                "${item.sourceName} · $dateStr UTC · Score $scoreLabel" + if (canOpen) " · Open ↗" else "",
                                                style = MaterialTheme.typography.labelSmall,
                                                color = if ((item.score ?: 0.0) > 0) upCol else if ((item.score ?: 0.0) < 0) downCol else MaterialTheme.colorScheme.onSurfaceVariant
                                            )
                                        }
                                    }
                                }
                            }
                        }

                        QuantForecastSection(
                            symbol = activeSym,
                            horizonDays = state.forecastHorizon,
                            busy = state.forecastBusy,
                            forecast = state.activeForecast(),
                            maturedSummary = state.activeMaturedScores(),
                            darkTheme = state.darkTheme,
                            cardBorder = cardBorder,
                            onHorizonChange = onSelectForecastHorizon,
                            onRunForecast = onRunForecast,
                            onScoreMatured = onScoreMaturedForecasts,
                            onQuickJump = onSelectTab,
                        )

                        QuantBacktestSection(
                            symbol = activeSym,
                            strategyId = state.backtestStrategyId,
                            feeBps = state.backtestFeeBps,
                            slippageBps = state.backtestSlippageBps,
                            lookbackDays = state.backtestLookbackDays,
                            busy = state.backtestBusy,
                            backtest = state.activeBacktest(),
                            darkTheme = state.darkTheme,
                            cardBorder = cardBorder,
                            onSelectStrategy = onSelectBacktestStrategy,
                            onFeeBpsChange = onBacktestFeeBpsChange,
                            onSlippageBpsChange = onBacktestSlippageBpsChange,
                            onLookbackDaysChange = onBacktestLookbackChange,
                            onRunBacktest = onRunQuantBacktest,
                        )

                        MarketBriefSection(
                            symbol = activeSym,
                            subtitle = MobileStrings.signalBriefSubtitle(state.locale),
                            busy = state.aiConsensusBusy,
                            brief = state.activeAiConsensus(),
                            cardBorder = cardBorder,
                            onGenerateBrief = onRunAiConsensus,
                        )

                        val activeMl = state.activeModelCard()
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            color = MaterialTheme.colorScheme.surface,
                            shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Quantitative Calibration", fontWeight = FontWeight.Bold)
                                OutlinedButton(
                                    onClick = onEvaluateMlBaseline,
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Evaluate Calibration Baseline")
                                }
                                if (activeMl != null) {
                                    Text(
                                        "${activeMl.modelName} v${activeMl.version} · Train ${activeMl.trainSamples} / Purged ${activeMl.embargoBars} / Test ${activeMl.testSamples}",
                                        style = MaterialTheme.typography.bodySmall,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                    Text(
                                        "Brier: %.4f (baseline %.4f) · LogLoss: %s (baseline %s) · BalAcc: %s".format(
                                            activeMl.modelBrier,
                                            activeMl.baselineBrier,
                                            activeMl.modelLogLoss?.let { "%.4f".format(it) } ?: "—",
                                            activeMl.baselineLogLoss?.let { "%.4f".format(it) } ?: "—",
                                            activeMl.modelBalancedAccuracy?.let { "%.3f".format(it) } ?: "—"
                                        ),
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                    Text(
                                        if (activeMl.modelBrier >= activeMl.baselineBrier)
                                            "Naive baseline outperformed or tied this calibration — production signals remain deterministic."
                                        else
                                            "Advisory calibration only; deterministic strategy rules remain authoritative.",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                            }
                        }
                        }
                    }
                }

                MobileNavTab.Journal -> {
                    val journalScroll = rememberScrollState()
                    var manSide by remember { mutableStateOf("long") }
                    var manEntryText by remember { mutableStateOf("6100") }
                    var manQtyText by remember { mutableStateOf("100") }
                    var manNotesText by remember { mutableStateOf("") }
                    val upCol = MarketPlusTokens.upColor(state.darkTheme)
                    val downCol = MarketPlusTokens.downColor(state.darkTheme)

                    Column(
                        modifier = Modifier.fillMaxWidth().weight(1f).verticalScroll(journalScroll),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Card(
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
                            border = cardBorder
                        ) {
                            Text(
                                text = MobileStrings.journalBanner(state.locale),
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
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text("Track Record", fontWeight = FontWeight.Bold, modifier = Modifier.semantics { heading() })
                                val tr = state.journalTrackRecord
                                Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    MetricTile("Logged / Open", "${tr?.totalLogged ?: 0} / ${tr?.openCount ?: 0}", Modifier.weight(1f).fillMaxHeight())
                                    MetricTile("Wins / Losses", "${tr?.wins ?: 0}W / ${tr?.losses ?: 0}L", Modifier.weight(1f).fillMaxHeight())
                                }
                                Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    MetricTile("Hit Rate", tr?.hitRatePct?.let { "%.1f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight(), valueColor = upCol)
                                    MetricTile("Expectancy", tr?.expectancyR?.let { "%+.2fR".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                                }
                                Button(
                                    onClick = onEvaluateJournal,
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Evaluate Journal")
                                }
                            }
                        }

                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            val openNotes = state.manualPositions.filter { it.status == "open" }
                            val closedNotes = state.manualPositions.count { it.status != "open" }
                            val openExposure = openNotes.sumOf { it.entryPrice * it.qty }
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text("Personal Exposure Summary", fontWeight = FontWeight.Bold)
                                Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    MetricTile("Open Notes", "${openNotes.size}", Modifier.weight(1f).fillMaxHeight())
                                    MetricTile("Closed", "$closedNotes", Modifier.weight(1f).fillMaxHeight())
                                    MetricTile("Basis Total", if (openExposure > 0) formatCompactNumber(openExposure) else "0", Modifier.weight(1f).fillMaxHeight())
                                }
                            }
                        }

                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Immutable Recommendations (${state.journalEntries.size})", fontWeight = FontWeight.Bold)
                                if (state.journalEntries.isEmpty()) {
                                    Text("Run analysis in Research to log setups automatically.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                } else {
                                    state.journalEntries.take(8).forEach { rec ->
                                        HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                            verticalAlignment = Alignment.CenterVertically
                                        ) {
                                            Column(modifier = Modifier.weight(1f)) {
                                                Text("${rec.symbol} · ${rec.direction.uppercase()} (${rec.providerId})", fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.bodySmall)
                                                Text("Entry ${rec.entryLow}–${rec.entryHigh} · SL ${rec.stopLoss} · TP1 ${rec.tp1}", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                            }
                                            Text(
                                                text = rec.status + (rec.realizedR?.let { " (%+.2fR)".format(it) } ?: ""),
                                                style = MaterialTheme.typography.labelSmall,
                                                color = if (rec.status.contains("tp")) upCol else if (rec.status == "stop_hit") downCol else MaterialTheme.colorScheme.onSurfaceVariant,
                                                fontWeight = FontWeight.Bold
                                            )
                                        }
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
                                Text("Manual Positions (Personal Notes Only)", fontWeight = FontWeight.Bold)
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    OutlinedButton(
                                        onClick = { manSide = "long" },
                                        colors = if (manSide == "long") ButtonDefaults.outlinedButtonColors(containerColor = MaterialTheme.colorScheme.primaryContainer) else ButtonDefaults.outlinedButtonColors(),
                                        modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)
                                    ) { Text("Long") }
                                    OutlinedButton(
                                        onClick = { manSide = "short" },
                                        colors = if (manSide == "short") ButtonDefaults.outlinedButtonColors(containerColor = MaterialTheme.colorScheme.primaryContainer) else ButtonDefaults.outlinedButtonColors(),
                                        modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)
                                    ) { Text("Short") }
                                }
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    OutlinedTextField(value = manEntryText, onValueChange = { manEntryText = it }, label = { Text("Entry Price") }, modifier = Modifier.weight(1f))
                                    OutlinedTextField(value = manQtyText, onValueChange = { manQtyText = it }, label = { Text("Qty") }, modifier = Modifier.weight(1f))
                                }
                                OutlinedTextField(value = manNotesText, onValueChange = { manNotesText = it }, label = { Text("Note") }, modifier = Modifier.fillMaxWidth())
                                OutlinedButton(
                                    onClick = {
                                        onAddManualPosition(
                                            manSide,
                                            manEntryText.toDoubleOrNull() ?: 0.0,
                                            manQtyText.toDoubleOrNull() ?: 0.0,
                                            manNotesText
                                        )
                                        manNotesText = ""
                                    },
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Log Manual Position")
                                }
                                state.manualPositions.forEach { pos ->
                                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.SpaceBetween,
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text("${pos.symbol} ${pos.side.uppercase()} @ ${pos.entryPrice} (${pos.qty})", style = MaterialTheme.typography.bodySmall, fontWeight = FontWeight.SemiBold)
                                            Text("${pos.status}${pos.exitPrice?.let { " · Exit $it" } ?: ""}${if (pos.notes.isNotBlank()) " · ${pos.notes}" else ""}", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        }
                                        if (pos.status == "open") {
                                            TextButton(
                                                onClick = { onCloseManualPosition(pos.id, state.bars.lastOrNull()?.close ?: pos.entryPrice) },
                                                modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                            ) {
                                                Text("Close")
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                MobileNavTab.Settings -> {
                    val settingsScroll = rememberScrollState()
                    val apiKeyNames = listOf("idx_licensed_api_key", "twelvedata_api_key", "oanda_v20_api_key", "coingecko_api_key")
                    var selectedKeyName by remember { mutableStateOf("twelvedata_api_key") }
                    var rawKeyInput by remember { mutableStateOf("") }

                    Column(
                        modifier = Modifier.fillMaxWidth().weight(1f).verticalScroll(settingsScroll),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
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
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text("Background 15m Refresh (WorkManager)", fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.bodySmall)
                                        Text("Runs only when connected & battery not low", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    Switch(
                                        checked = state.workManagerEnabled,
                                        onCheckedChange = onToggleWorkManager,
                                    )
                                }
                                OutlinedButton(
                                    onClick = { onToggleWatchlist(state.selectedKey) },
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) {
                                    Text("Pin ${state.selectedKey.split(":").getOrNull(1) ?: state.selectedKey} to Watchlist (${state.watchlistKeys.size})")
                                }
                            }
                        }

                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Read-Only API Keys (Android Keystore)", fontWeight = FontWeight.Bold)
                                Text("Trade, withdraw, or order execution keys are rejected.", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                    apiKeyNames.forEach { kn ->
                                        val shortLbl = when (kn) {
                                            "idx_licensed_api_key" -> "IDX"
                                            "twelvedata_api_key" -> "TwelveData"
                                            "oanda_v20_api_key" -> "OANDA"
                                            else -> "CG"
                                        }
                                        OutlinedButton(
                                            onClick = { selectedKeyName = kn },
                                            contentPadding = PaddingValues(horizontal = 6.dp, vertical = 4.dp),
                                            colors = if (selectedKeyName == kn) ButtonDefaults.outlinedButtonColors(containerColor = MaterialTheme.colorScheme.primaryContainer) else ButtonDefaults.outlinedButtonColors(),
                                            modifier = Modifier.weight(1f).defaultMinSize(minHeight = 48.dp)
                                        ) { Text(shortLbl, style = MaterialTheme.typography.labelSmall, maxLines = 1) }
                                    }
                                }
                                OutlinedTextField(
                                    value = rawKeyInput,
                                    onValueChange = { rawKeyInput = it },
                                    visualTransformation = PasswordVisualTransformation(),
                                    label = { Text("Read-only key ($selectedKeyName)") },
                                    modifier = Modifier.fillMaxWidth()
                                )
                                Button(
                                    onClick = {
                                        if (rawKeyInput.isNotBlank()) {
                                            onSaveApiKey(selectedKeyName, rawKeyInput.trim())
                                            rawKeyInput = ""
                                        }
                                    },
                                    modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                                ) { Text("Save Read-Only Key") }
                            }
                        }

                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Data Sources & Test Connection", fontWeight = FontWeight.Bold)
                                state.providers.forEach { prov ->
                                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.SpaceBetween,
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text(prov.name, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.bodySmall)
                                            Text(
                                                (if (prov.healthy) "Connected" else if (prov.configured) "Ready" else "Key/CSV needed") +
                                                    (prov.lastLatencyMs?.let { " · ${it}ms" } ?: "") +
                                                    (prov.lastError?.let { " · $it" } ?: ""),
                                                style = MaterialTheme.typography.labelSmall,
                                                color = if (prov.lastError != null) MarketPlusTokens.downColor(state.darkTheme) else MaterialTheme.colorScheme.onSurfaceVariant,
                                                maxLines = 2,
                                                overflow = TextOverflow.Ellipsis
                                            )
                                        }
                                        OutlinedButton(
                                            onClick = { onTestProvider(prov.id) },
                                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                                        ) { Text("Test") }
                                    }
                                }
                            }
                        }

                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = cardBorder
                        ) {
                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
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

    if (showDrawToolsSheet) {
        DrawToolsSheet(
            state = state,
            onDismiss = { showDrawToolsSheet = false },
            onToggleMagnetSnap = onToggleMagnetSnap,
            onUndoDrawing = onUndoDrawing,
            onRedoDrawing = onRedoDrawing,
            onSelectDrawingTool = onSelectDrawingTool,
            onUpdateDrawing = onUpdateDrawing,
            onDeleteDrawing = onDeleteDrawing,
        )
    }

    if (showSymbolSearchSheet) {
        SymbolSearchSheet(
            state = state,
            cardBorder = cardBorder,
            onDismiss = { showSymbolSearchSheet = false },
            onSearchQueryChange = onSearchQueryChange,
            onAssetFilterChange = onAssetFilterChange,
            onSelectSearchInstrument = onSelectSearchInstrument,
        )
    }

    activeConceptHelp?.let { key ->
        ConceptHelpSheet(
            concept = key,
            locale = state.locale,
            onDismiss = { activeConceptHelp = null }
        )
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

            // Draw Wolfe Wave 1-3-5 / 2-4 channels + Point 5 BUY (green up) / SELL (red down) triangles
            val latestChannel = patterns.lastOrNull { it.category == "wolfe_wave" && it.channelPoints.size == 5 }
            if (latestChannel != null) {
                fun drawTrendLine(indices: List<Int>, lineCol: Color) {
                    val pts = indices.mapNotNull { pos ->
                        val (bIdx, px) = latestChannel.channelPoints[pos]
                        val rel = bIdx - startIdx
                        if (rel in slice.indices) {
                            val x = rel * stepX + stepX / 2f
                            val y = ((maxHigh - px) / range * size.height).toFloat()
                            Offset(x, y)
                        } else null
                    }
                    if (pts.size >= 2) {
                        for (k in 0 until pts.size - 1) {
                            drawLine(lineCol, pts[k], pts[k + 1], strokeWidth = 2f)
                        }
                    }
                }
                val chColor = if (latestChannel.signal == "BUY") Color(0xFF16A34A) else Color(0xFFDC2626)
                drawTrendLine(listOf(0, 2, 4), chColor.copy(alpha = 0.75f))
                drawTrendLine(listOf(1, 3), Color(0xFF64748B).copy(alpha = 0.75f))
            }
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

@Composable
private fun IdxIntelligenceCard(
    symbol: String,
    equity: LiveEquityCard?,
    fundamentals: MobileFundamentalDetail?,
    brokerFlow: MobileBrokerFlowSummary?,
    upCol: Color,
    downCol: Color,
    darkTheme: Boolean,
    cardBorder: BorderStroke,
    onImportBrokerFlow: (String) -> Unit,
) {
    var importPath by remember(symbol) { mutableStateOf("") }
    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = MaterialTheme.colorScheme.surface,
        shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
        border = cardBorder
    ) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text("IDX Fundamentals & Broker Flow ($symbol)", fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
                fundamentals?.rating?.let { r ->
                    VerdictBadge(r, r, darkTheme)
                }
            }

            val pe = fundamentals?.peRatio ?: equity?.peRatio
            val pb = fundamentals?.pbRatio ?: equity?.pbRatio
            val roe = fundamentals?.roePct ?: equity?.roePct
            val nm = fundamentals?.netMarginPct ?: equity?.netMarginPct
            if (pe != null || pb != null || roe != null || nm != null) {
                Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    MetricTile("P/E Ratio", pe?.let { "%.2fx".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                    MetricTile("P/B Ratio", pb?.let { "%.2fx".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                    MetricTile("ROE", roe?.let { "%.1f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                    MetricTile("Net Margin", nm?.let { "%.1f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                }
            } else {
                Text(
                    "Fundamental ratios load automatically after live symbol sync.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }

            if (fundamentals != null && (fundamentals.nimPct != null || fundamentals.nplPct != null || fundamentals.carPct != null || fundamentals.ldrPct != null || fundamentals.casaPct != null)) {
                Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    MetricTile("NIM", fundamentals.nimPct?.let { "%.2f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                    MetricTile("NPL", fundamentals.nplPct?.let { "%.2f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                    MetricTile("CAR", fundamentals.carPct?.let { "%.1f%%".format(it) } ?: "N/A", Modifier.weight(1f).fillMaxHeight())
                    MetricTile("CASA / LDR", "${fundamentals.casaPct?.let { "%.0f%%".format(it) } ?: "—"} / ${fundamentals.ldrPct?.let { "%.0f%%".format(it) } ?: "—"}", Modifier.weight(1.3f).fillMaxHeight())
                }
            }

            fundamentals?.drivers?.take(3)?.forEach { drv ->
                Text("• $drv", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outline)
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text("Broker Flow Proxy", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
                brokerFlow?.let { bf ->
                    VerdictBadge(bf.phaseLabel, bf.phaseLabel, darkTheme)
                }
            }
            if (brokerFlow != null && brokerFlow.windowSessions > 0) {
                Row(modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    MetricTile("Concentration (HHI)", "%.3f".format(brokerFlow.hhiConcentration), Modifier.weight(1f).fillMaxHeight())
                    MetricTile("Foreign Net", formatCompactNumber(brokerFlow.foreignNetValue), Modifier.weight(1f).fillMaxHeight(), valueColor = if (brokerFlow.foreignNetValue >= 0) upCol else downCol)
                }
                if (brokerFlow.topBuyers.isNotEmpty()) {
                    Text(
                        "Top Buyers: " + brokerFlow.topBuyers.take(3).joinToString(" · ") { "${it.brokerCode} (${formatCompactNumber(it.netValue)})" },
                        style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                        color = upCol
                    )
                }
                if (brokerFlow.topSellers.isNotEmpty()) {
                    Text(
                        "Top Sellers: " + brokerFlow.topSellers.take(3).joinToString(" · ") { "${it.brokerCode} (${formatCompactNumber(it.netValue)})" },
                        style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                        color = downCol
                    )
                }
                Text(
                    "Heuristic proxy across ${brokerFlow.windowSessions} session(s) (Skew Top-3: %.1f%%).".format(brokerFlow.skewTop3),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            } else {
                Text(
                    "Broker Summary unavailable — import an authorized IDX broker CSV or JSON export to compute accumulation proxies.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    OutlinedTextField(
                        value = importPath,
                        onValueChange = { importPath = it },
                        singleLine = true,
                        label = { Text("Authorized IDX File Path") },
                        placeholder = { Text("/sdcard/Download/broker_summary.csv") },
                        modifier = Modifier.weight(1f)
                    )
                    OutlinedButton(
                        onClick = { if (importPath.isNotBlank()) onImportBrokerFlow(importPath.trim()) },
                        enabled = importPath.isNotBlank(),
                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                    ) {
                        Text("Import")
                    }
                }
            }
        }
    }
}
