package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.MobileAiConsensusCard
import com.adriansyahabidin.marketplus.shared.MobileEquityPoint
import com.adriansyahabidin.marketplus.shared.MobileForecastCard
import com.adriansyahabidin.marketplus.shared.MobileMaturedScoreSummary
import com.adriansyahabidin.marketplus.shared.MobileNavTab
import com.adriansyahabidin.marketplus.shared.MobileQuantBacktestCard

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun QuantForecastSection(
    symbol: String,
    horizonDays: Int,
    busy: Boolean,
    forecast: MobileForecastCard?,
    maturedSummary: MobileMaturedScoreSummary? = null,
    darkTheme: Boolean,
    cardBorder: BorderStroke,
    onHorizonChange: (Int) -> Unit,
    onRunForecast: (Int) -> Unit,
    onScoreMatured: () -> Unit = {},
    onQuickJump: (MobileNavTab) -> Unit,
) {
    val upCol = MarketPlusTokens.upColor(darkTheme)
    val downCol = MarketPlusTokens.downColor(darkTheme)

    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = MaterialTheme.colorScheme.surface,
        shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
        border = cardBorder
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Text(
                text = "Scenario Forecast ($symbol)",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold
            )
            Text(
                text = "Estimated upside, base, and downside price scenarios validated out of sample",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )

            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                FilterChip(
                    selected = horizonDays == 7,
                    onClick = { onHorizonChange(7) },
                    label = { Text("7D") },
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                )
                FilterChip(
                    selected = horizonDays == 20,
                    onClick = { onHorizonChange(20) },
                    label = { Text("20D") },
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                )
                OutlinedButton(
                    onClick = { onQuickJump(MobileNavTab.Chart) },
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                ) {
                    Text("Chart")
                }
                OutlinedButton(
                    onClick = { onQuickJump(MobileNavTab.Journal) },
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                ) {
                    Text("Journal")
                }
                OutlinedButton(
                    onClick = onScoreMatured,
                    enabled = !busy,
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                ) {
                    Text("Past Results")
                }
            }

            maturedSummary?.let { ms ->
                Surface(
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                ) {
                    val avgQ50 = ms.avgPinballQ50?.let { " · Median error %.4f".format(it) } ?: ""
                    Text(
                        text = if (ms.count == 0) {
                            "No matured prior forecasts ready for scoring yet."
                        } else {
                            "Past forecasts: ${ms.count} scored · ${ms.inBandCount}/${ms.count} within 80% range$avgQ50"
                        },
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 6.dp),
                        style = MaterialTheme.typography.labelMedium
                    )
                }
            }

            Button(
                onClick = { onRunForecast(horizonDays) },
                enabled = !busy,
                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
            ) {
                Text(if (busy) "Computing ${horizonDays}D Scenarios..." else "Run ${horizonDays}D Forecast")
            }

            if (forecast != null) {
                Surface(
                    color = if (forecast.promoted) upCol.copy(alpha = 0.12f) else MaterialTheme.colorScheme.surfaceVariant,
                    shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                ) {
                    Text(
                        text = if (forecast.promoted) {
                            "✓ Validated across ${forecast.foldsEvaluated} historical windows"
                        } else {
                            "⚠ ${forecast.statusLabel} (${forecast.foldsEvaluated} historical windows)"
                        },
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 6.dp),
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = FontWeight.SemiBold
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MetricTile(
                        "Downside (q10)",
                        "%.2f (▼ %.2f%%)".format(forecast.q10Price, forecast.q10Ret * 100.0),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = downCol
                    )
                    MetricTile(
                        "Median Target",
                        "%.2f (%s%.2f%%)".format(
                            forecast.q50Price,
                            if (forecast.q50Ret >= 0) "▲ +" else "▼ ",
                            forecast.q50Ret * 100.0
                        ),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = if (forecast.q50Ret >= 0) upCol else downCol
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MetricTile(
                        "Upside (q90)",
                        "%.2f (▲ +%.2f%%)".format(forecast.q90Price, forecast.q90Ret * 100.0),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = upCol
                    )
                    MetricTile(
                        "80% Hit Rate",
                        "%.1f%%".format(forecast.coverage80 * 100.0),
                        Modifier.weight(1f).fillMaxHeight()
                    )
                }
                if (forecast.calendarId.isNotBlank() || forecast.maeOos != null) {
                    val calPart = forecast.calendarId.ifBlank { "CALENDAR" }
                    val regPart = forecast.regimeLabel.ifBlank { "N/A" }
                    val dirPart = forecast.directionalAccuracy?.let { " · DirAcc %.1f%%".format(it * 100.0) } ?: ""
                    val errPart = forecast.maeOos?.let { " · MAE %.4f".format(it) } ?: ""
                    Text(
                        text = "$calPart · Regime: $regPart$dirPart$errPart",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }

            Surface(
                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.6f),
                shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
            ) {
                Text(
                    text = forecast?.disclaimer
                        ?: "Research forecast only. Past performance does not indicate future returns; not OJK-licensed advice.",
                    modifier = Modifier.fillMaxWidth().padding(10.dp),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun QuantBacktestSection(
    symbol: String,
    strategyId: String,
    feeBps: String,
    slippageBps: String,
    lookbackDays: Int,
    busy: Boolean,
    backtest: MobileQuantBacktestCard?,
    darkTheme: Boolean,
    cardBorder: BorderStroke,
    onSelectStrategy: (String) -> Unit,
    onFeeBpsChange: (String) -> Unit,
    onSlippageBpsChange: (String) -> Unit,
    onLookbackDaysChange: (Int) -> Unit,
    onRunBacktest: (String) -> Unit,
) {
    val upCol = MarketPlusTokens.upColor(darkTheme)
    val downCol = MarketPlusTokens.downColor(darkTheme)
    var showTradeLog by remember(symbol, backtest?.configHash) { mutableStateOf(false) }
    val presets = listOf(
        "sma-cross" to "SMA Cross",
        "rsi-mean-reversion" to "RSI Mean Rev",
        "donchian-breakout" to "Donchian",
        "buy-and-hold" to "Buy & Hold",
    )
    val lookbacks = listOf(
        180 to "180D",
        365 to "1Y",
        1095 to "All",
    )
    val activePresetLabel = presets.firstOrNull { it.first == strategyId }?.second ?: strategyId

    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = MaterialTheme.colorScheme.surface,
        shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
        border = cardBorder
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Text(
                text = "Strategy Backtest ($symbol)",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold
            )
            Text(
                text = "Point-in-time historical test applying market settlement, tick, fee & slippage rules",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )

            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                presets.forEach { (id, label) ->
                    FilterChip(
                        selected = strategyId == id,
                        onClick = { onSelectStrategy(id) },
                        label = { Text(label) },
                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                    )
                }
            }

            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                lookbacks.forEach { (days, label) ->
                    FilterChip(
                        selected = lookbackDays == days,
                        onClick = { onLookbackDaysChange(days) },
                        label = { Text(label) },
                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                    )
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                OutlinedTextField(
                    value = feeBps,
                    onValueChange = onFeeBpsChange,
                    label = { Text("Fee (bps)") },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                    textStyle = MarketPlusTokens.tabular(MaterialTheme.typography.bodyMedium),
                    modifier = Modifier.weight(1f)
                )
                OutlinedTextField(
                    value = slippageBps,
                    onValueChange = onSlippageBpsChange,
                    label = { Text("Slippage (bps)") },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                    textStyle = MarketPlusTokens.tabular(MaterialTheme.typography.bodyMedium),
                    modifier = Modifier.weight(1f)
                )
            }

            Button(
                onClick = { onRunBacktest(strategyId) },
                enabled = !busy,
                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
            ) {
                Text(if (busy) "Running Historical Test..." else "Run Backtest ($activePresetLabel)")
            }

            if (backtest != null) {
                val retPrefix = if (backtest.totalReturnPct >= 0) "▲ +" else "▼ "
                val retColor = if (backtest.totalReturnPct >= 0) upCol else downCol
                val cagrPrefix = if (backtest.cagrPct >= 0) "▲ +" else "▼ "
                val cagrColor = if (backtest.cagrPct >= 0) upCol else downCol

                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MetricTile(
                        "Total Return",
                        "$retPrefix%.2f%%".format(backtest.totalReturnPct),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = retColor
                    )
                    MetricTile(
                        "CAGR",
                        "$cagrPrefix%.2f%%".format(backtest.cagrPct),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = cagrColor
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MetricTile(
                        "Sharpe Ratio",
                        "%.2f".format(backtest.sharpeRatio),
                        Modifier.weight(1f).fillMaxHeight()
                    )
                    MetricTile(
                        "Win Rate",
                        "%.1f%%".format(backtest.winRatePct),
                        Modifier.weight(1f).fillMaxHeight()
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MetricTile(
                        "Max Drawdown",
                        "▼ %.2f%%".format(backtest.maxDrawdownPct),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = downCol
                    )
                    val pfClean = if (kotlin.math.abs(backtest.profitFactor) < 1e-6) 0.0 else backtest.profitFactor
                    MetricTile(
                        "Profit Factor",
                        if (backtest.profitFactor.isFinite()) "%.2f".format(pfClean) else "—",
                        Modifier.weight(1f).fillMaxHeight()
                    )
                }
                MetricTile(
                    "Trades & Execution Costs",
                    "${backtest.tradeCount} trades · %.0f fees+slip".format(backtest.feesPaid + backtest.slippagePaid),
                    Modifier.fillMaxWidth()
                )

                if (backtest.equityCurve.size >= 2) {
                    BacktestEquityCurveCard(
                        curve = backtest.equityCurve,
                        positive = backtest.totalReturnPct >= 0.0,
                        upCol = upCol,
                        downCol = downCol,
                        gridCol = MaterialTheme.colorScheme.outline,
                    )
                }

                if (backtest.trades.isNotEmpty()) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "Trade Log (${backtest.trades.size})",
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = FontWeight.SemiBold
                        )
                        TextButton(
                            onClick = { showTradeLog = !showTradeLog },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text(if (showTradeLog) "Hide Trades" else "Inspect Trades")
                        }
                    }
                    if (showTradeLog) {
                        backtest.trades.take(25).forEach { trade ->
                            val isBuy = trade.side.equals("Buy", ignoreCase = true)
                            val pnlVal = trade.pnl
                            val tCol = when {
                                pnlVal != null && pnlVal > 0 -> upCol
                                pnlVal != null && pnlVal < 0 -> downCol
                                isBuy -> upCol
                                else -> downCol
                            }
                            val dateStr = runCatching {
                                java.time.Instant.ofEpochMilli(trade.timestamp).toString().take(10)
                            }.getOrDefault("Bar #")
                            HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                    Text(
                                        text = "${trade.side.uppercase()} · $dateStr",
                                        style = MarketPlusTokens.tabular(MaterialTheme.typography.labelMedium),
                                        fontWeight = FontWeight.SemiBold,
                                        color = tCol
                                    )
                                    Text(
                                        text = "Price %,.2f · Qty %,.0f · Fee %,.2f".format(trade.price, trade.qty, trade.fees),
                                        style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                                Text(
                                    text = pnlVal?.let { "%s%,.2f".format(if (it >= 0) "▲ +" else "▼ ", it) } ?: "Entry",
                                    style = MarketPlusTokens.tabular(MaterialTheme.typography.labelMedium),
                                    fontWeight = FontWeight.Bold,
                                    color = tCol
                                )
                            }
                        }
                    }
                }

                Text(
                    text = "Run ${backtest.configHash.take(8)} · Engine v${backtest.engineVersion} · Historical test only",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}

@Composable
private fun BacktestEquityCurveCard(
    curve: List<MobileEquityPoint>,
    positive: Boolean,
    upCol: androidx.compose.ui.graphics.Color,
    downCol: androidx.compose.ui.graphics.Color,
    gridCol: androidx.compose.ui.graphics.Color,
) {
    val lineCol = if (positive) upCol else downCol
    val startEq = curve.firstOrNull()?.equity ?: 0.0
    val endEq = curve.lastOrNull()?.equity ?: 0.0
    val minEq = curve.minOfOrNull { it.equity } ?: 0.0
    val maxEq = curve.maxOfOrNull { it.equity } ?: 1.0

    Surface(
        color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f),
        shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(10.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = "Equity Curve (${curve.size} points)",
                    style = MaterialTheme.typography.labelMedium,
                    fontWeight = FontWeight.SemiBold
                )
                Text(
                    text = "End %,.0f".format(endEq),
                    style = MarketPlusTokens.tabular(MaterialTheme.typography.labelMedium),
                    fontWeight = FontWeight.Bold,
                    color = lineCol
                )
            }
            Canvas(
                modifier = Modifier.fillMaxWidth().height(110.dp)
            ) {
                val range = (maxEq - minEq).coerceAtLeast(1e-6)
                val baseY = ((maxEq - startEq) / range * size.height).toFloat().coerceIn(0f, size.height)
                drawLine(
                    color = gridCol.copy(alpha = 0.7f),
                    start = Offset(0f, baseY),
                    end = Offset(size.width, baseY),
                    strokeWidth = 1.5f,
                    pathEffect = PathEffect.dashPathEffect(floatArrayOf(6f, 6f), 0f)
                )
                val linePath = Path()
                val fillPath = Path()
                val step = if (curve.size > 1) size.width / (curve.size - 1) else size.width
                curve.forEachIndexed { idx, pt ->
                    val x = idx * step
                    val y = ((maxEq - pt.equity) / range * size.height).toFloat().coerceIn(0f, size.height)
                    if (idx == 0) {
                        linePath.moveTo(x, y)
                        fillPath.moveTo(x, size.height)
                        fillPath.lineTo(x, y)
                    } else {
                        linePath.lineTo(x, y)
                        fillPath.lineTo(x, y)
                    }
                }
                fillPath.lineTo(size.width, size.height)
                fillPath.close()
                drawPath(fillPath, color = lineCol.copy(alpha = 0.14f))
                drawPath(linePath, color = lineCol, style = Stroke(width = 3f, cap = StrokeCap.Round))
            }
            val startDate = curve.firstOrNull()?.let {
                runCatching { java.time.Instant.ofEpochMilli(it.ts).toString().take(10) }.getOrDefault("")
            } ?: ""
            val endDate = curve.lastOrNull()?.let {
                runCatching { java.time.Instant.ofEpochMilli(it.ts).toString().take(10) }.getOrDefault("")
            } ?: ""
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = startDate,
                    style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                Text(
                    text = endDate,
                    style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            Text(
                text = "Range Low %,.0f · High %,.0f".format(minEq, maxEq),
                style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}

@Composable
fun MarketBriefSection(
    symbol: String,
    subtitle: String,
    busy: Boolean,
    brief: MobileAiConsensusCard?,
    cardBorder: BorderStroke,
    onGenerateBrief: () -> Unit,
) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = MaterialTheme.colorScheme.surface,
        shape = RoundedCornerShape(MarketPlusTokens.RadiusMd),
        border = cardBorder
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Text(
                text = "Market Brief ($symbol)",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold
            )
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )

            Button(
                onClick = onGenerateBrief,
                enabled = !busy,
                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
            ) {
                Text(if (busy) "Synthesizing Brief..." else "Generate Market Brief")
            }

            if (brief != null) {
                Surface(
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                ) {
                    Text(
                        text = if (brief.verdict.isNotBlank()) "${brief.verdict} · ${brief.mode}" else brief.mode,
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 6.dp),
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = FontWeight.SemiBold
                    )
                }
                Text(brief.summary, style = MaterialTheme.typography.bodySmall)
                brief.roles.forEach { role ->
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(role.role, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.labelMedium)
                        Text(role.summary, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        if (role.citations.isNotEmpty()) {
                            Text(
                                "Sources: ${role.citations.joinToString(", ")}",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                    }
                }
                Text(
                    brief.disclaimer,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}
