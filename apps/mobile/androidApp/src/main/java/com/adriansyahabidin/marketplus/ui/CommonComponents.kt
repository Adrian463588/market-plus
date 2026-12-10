package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.*
import java.text.NumberFormat
import java.util.Locale

internal fun formatCurrencyAmount(raw: String): String {
    val d = raw.toDoubleOrNull() ?: return raw
    return NumberFormat.getNumberInstance(Locale.US).apply {
        maximumFractionDigits = 2
    }.format(d)
}

internal fun formatCompactNumber(v: Double): String {
    val absV = kotlin.math.abs(v)
    return when {
        absV >= 1_000_000_000_000.0 -> "%.2fT".format(v / 1_000_000_000_000.0)
        absV >= 1_000_000_000.0 -> "%.2fB".format(v / 1_000_000_000.0)
        absV >= 1_000_000.0 -> "%.2fM".format(v / 1_000_000.0)
        absV >= 1_000.0 -> "%.1fK".format(v / 1_000.0)
        else -> "%.2f".format(v)
    }
}

internal fun formatWholeNumber(v: Double): String = "%,.0f".format(Locale.US, v)

@Composable
internal fun MetricTile(
    label: String,
    value: String,
    modifier: Modifier = Modifier,
    valueColor: Color = MaterialTheme.colorScheme.onSurface,
    containerColor: Color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f),
) {
    Surface(
        modifier = modifier,
        color = containerColor,
        shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
    ) {
        Column(modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp)) {
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Text(
                text = value,
                style = MarketPlusTokens.tabular(MaterialTheme.typography.bodySmall),
                fontWeight = FontWeight.SemiBold,
                color = valueColor
            )
        }
    }
}

@Composable
internal fun VerdictBadge(
    label: String,
    sentiment: String,
    darkTheme: Boolean,
) {
    val isUp = sentiment.contains("Buy", true) || sentiment.contains("Long", true) || sentiment.contains("Bull", true)
    val isDown = sentiment.contains("Sell", true) || sentiment.contains("Short", true) || sentiment.contains("Bear", true)
    val fg = when {
        isUp -> MarketPlusTokens.upColor(darkTheme)
        isDown -> MarketPlusTokens.downColor(darkTheme)
        else -> MaterialTheme.colorScheme.primary
    }
    val prefix = when {
        isUp -> "▲ "
        isDown -> "▼ "
        else -> "◆ "
    }
    Surface(
        color = fg.copy(alpha = 0.14f),
        shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
    ) {
        Text(
            text = "$prefix$label",
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
            fontWeight = FontWeight.Bold,
            style = MarketPlusTokens.tabular(MaterialTheme.typography.labelMedium),
            color = fg,
            maxLines = 1,
            softWrap = false,
        )
    }
}

@Composable
internal fun UiErrorBanner(
    err: UiError,
    darkTheme: Boolean,
    locale: AppLocale,
    onRetry: () -> Unit,
) {
    var showDetails by remember(err) { mutableStateOf(false) }
    val downCol = MarketPlusTokens.downColor(darkTheme)
    Surface(
        color = MarketPlusTokens.errorContainer(darkTheme),
        shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
        border = BorderStroke(1.dp, downCol.copy(alpha = 0.6f)),
        modifier = Modifier
            .fillMaxWidth()
            .semantics { liveRegion = LiveRegionMode.Polite }
    ) {
        Column(
            modifier = Modifier.padding(MarketPlusTokens.Space3),
            verticalArrangement = Arrangement.spacedBy(MarketPlusTokens.Space2)
        ) {
            Text(
                text = err.title,
                style = MaterialTheme.typography.titleSmall,
                fontWeight = FontWeight.Bold,
                color = downCol
            )
            Text(
                text = err.message,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurface
            )
            Row(
                horizontalArrangement = Arrangement.spacedBy(MarketPlusTokens.Space2),
                verticalAlignment = Alignment.CenterVertically
            ) {
                OutlinedButton(
                    onClick = onRetry,
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                ) {
                    Text(MobileStrings.retry(locale))
                }
                if (!err.technicalDetails.isNullOrBlank()) {
                    TextButton(
                        onClick = { showDetails = !showDetails },
                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                    ) {
                        Text(MobileStrings.details(showDetails, locale))
                    }
                }
            }
            if (showDetails && !err.technicalDetails.isNullOrBlank()) {
                Text(
                    text = err.technicalDetails!!,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}

@Composable
internal fun ResearchLoadingSkeleton() {
    Surface(
        modifier = Modifier.fillMaxWidth().semantics {
            liveRegion = LiveRegionMode.Polite
            contentDescription = "Loading live research"
        },
        color = MaterialTheme.colorScheme.surface,
        shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    ) {
        Column(
            modifier = Modifier.padding(MarketPlusTokens.Space4),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Box(Modifier.fillMaxWidth(0.55f).height(20.dp).background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(6.dp)))
            Box(Modifier.fillMaxWidth(0.8f).height(14.dp).background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(6.dp)))
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.weight(1f).height(52.dp).background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(8.dp)))
                Box(Modifier.weight(1f).height(52.dp).background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(8.dp)))
            }
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.weight(1f).height(52.dp).background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(8.dp)))
                Box(Modifier.weight(1f).height(52.dp).background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(8.dp)))
            }
        }
    }
}

@Composable
internal fun CatalogStatus(state: MobileUiState, empty: Boolean, search: (String) -> Unit) {
    val message = when {
        state.searching -> "Searching providers…"
        state.searchFailed -> "Provider search unavailable. Check your connection."
        empty -> "No instruments match. Try a symbol or change the market filter."
        else -> return
    }
    Text(message, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    if (state.searchFailed) {
        TextButton(
            onClick = { search(state.searchQuery) },
            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
        ) { Text("Retry search") }
    }
}

@Composable
internal fun MarketPlusNavigation(
    activeTab: MobileNavTab,
    locale: AppLocale,
    onSelectTab: (MobileNavTab) -> Unit,
) {
    val tabs = MobileNavTab.entries.map { it to MobileStrings.tabLabel(it, locale) }
    val labelStyle = MaterialTheme.typography.labelMedium
    val textMeasurer = rememberTextMeasurer()
    val widestLabel = with(LocalDensity.current) {
        tabs.maxOf { (_, label) -> textMeasurer.measure(label, labelStyle).size.width }.toDp()
    }
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val tabWidth = maxOf(48.dp, widestLabel + 16.dp)
        val columns = (maxWidth / tabWidth).toInt().coerceIn(1, tabs.size)
        Column {
            tabs.chunked(columns).forEach { row ->
                NavigationBar(
                    containerColor = MaterialTheme.colorScheme.surface,
                    windowInsets = WindowInsets(0, 0, 0, 0),
                ) {
                    row.forEach { (tab, label) ->
                        val selected = activeTab == tab
                        val tint = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant
                        NavigationBarItem(
                            selected = selected,
                            onClick = { onSelectTab(tab) },
                            icon = { TabIcon(tab = tab, tint = tint) },
                            label = { Text(label, style = labelStyle) },
                            modifier = Modifier
                                .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
                                .semantics { contentDescription = "Open $label tab" },
                        )
                    }
                }
            }
        }
    }
}

@Composable
internal fun TabIcon(tab: MobileNavTab, tint: Color) {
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
            MobileNavTab.Journal -> {
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.16f, h * 0.24f),
                    size = Size(w * 0.68f, h * 0.54f),
                    cornerRadius = CornerRadius(4f, 4f),
                    style = stroke
                )
                drawLine(tint, Offset(w * 0.28f, h * 0.44f), Offset(w * 0.72f, h * 0.44f), strokeWidth = 2.6f)
                drawLine(tint, Offset(w * 0.28f, h * 0.60f), Offset(w * 0.58f, h * 0.60f), strokeWidth = 2.6f)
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
