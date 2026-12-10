package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.BorderStroke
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
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.MobileAiConsensusCard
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
                text = "7D / 20D Quantile Forecast ($symbol)",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold
            )
            Text(
                text = "Probabilistic q10 / q50 / q90 bands gated against M0 & M1 baselines",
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
                    Text("GP Chart")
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
                    Text("Check Past Results")
                }
            }

            maturedSummary?.let { ms ->
                Surface(
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                ) {
                    val avgQ50 = ms.avgPinballQ50?.let { " · Avg Q50 Pinball %.4f".format(it) } ?: ""
                    Text(
                        text = if (ms.count == 0) {
                            "No matured prior forecasts ready for scoring yet."
                        } else {
                            "Past forecasts: ${ms.count} scored · ${ms.inBandCount}/${ms.count} in 80% band$avgQ50"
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
                Text(if (busy) "Computing ${horizonDays}D Bands..." else "Run ${horizonDays}D Quantile Forecast")
            }

            if (forecast != null) {
                Surface(
                    color = if (forecast.promoted) upCol.copy(alpha = 0.12f) else MaterialTheme.colorScheme.surfaceVariant,
                    shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                ) {
                    Text(
                        text = if (forecast.promoted) {
                            "✓ Promoted: ${forecast.modelName} (${forecast.foldsEvaluated} folds)"
                        } else {
                            "⚠ ${forecast.statusLabel} · Active: ${forecast.modelName} (${forecast.foldsEvaluated} folds)"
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
                        "q10 Band",
                        "%.2f (▼ %.2f%%)".format(forecast.q10Price, forecast.q10Ret * 100.0),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = downCol
                    )
                    MetricTile(
                        "q50 Median",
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
                        "q90 Band",
                        "%.2f (▲ +%.2f%%)".format(forecast.q90Price, forecast.q90Ret * 100.0),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = upCol
                    )
                    MetricTile(
                        "80% Coverage",
                        "%.1f%% · Pinball %.4f".format(forecast.coverage80 * 100.0, forecast.pinballOos),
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
    busy: Boolean,
    backtest: MobileQuantBacktestCard?,
    darkTheme: Boolean,
    cardBorder: BorderStroke,
    onSelectStrategy: (String) -> Unit,
    onRunBacktest: (String) -> Unit,
) {
    val upCol = MarketPlusTokens.upColor(darkTheme)
    val downCol = MarketPlusTokens.downColor(darkTheme)
    val presets = listOf(
        "sma-cross" to "SMA Cross",
        "rsi-mean-reversion" to "RSI Mean Rev",
        "donchian-breakout" to "Donchian",
        "buy-and-hold" to "Buy & Hold",
    )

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
                text = "Walk-Forward Quant Backtest ($symbol)",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold
            )
            Text(
                text = "Historical test with BEI T+2, ARA/ARB, fees, spread & slippage rules",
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

            Button(
                onClick = { onRunBacktest(strategyId) },
                enabled = !busy,
                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
            ) {
                Text(if (busy) "Running Historical Test..." else "Run Historical Test ($strategyId)")
            }

            if (backtest != null) {
                val retPrefix = if (backtest.totalReturnPct >= 0) "▲ +" else "▼ "
                val retColor = if (backtest.totalReturnPct >= 0) upCol else downCol
                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    MetricTile(
                        "Net Return",
                        "$retPrefix%.2f%%".format(backtest.totalReturnPct),
                        Modifier.weight(1f).fillMaxHeight(),
                        valueColor = retColor
                    )
                    MetricTile(
                        "Sharpe / Win",
                        "%.2f · %.1f%%".format(backtest.sharpeRatio, backtest.winRatePct),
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
                    MetricTile(
                        "Trades / Fees",
                        "${backtest.tradeCount} · %.0f".format(backtest.feesPaid + backtest.slippagePaid),
                        Modifier.weight(1f).fillMaxHeight()
                    )
                }
                Text(
                    text = "Manifest ${backtest.configHash.take(10)} · Engine v${backtest.engineVersion} · Historical test only",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}

@Composable
fun AiConsensusSection(
    symbol: String,
    busy: Boolean,
    consensus: MobileAiConsensusCard?,
    cardBorder: BorderStroke,
    onRunConsensus: () -> Unit,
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
                text = "AI Research Consensus ($symbol)",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold
            )
            Text(
                text = "Synthesizes cached prices, news & risk metrics with deterministic fallback",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )

            Button(
                onClick = onRunConsensus,
                enabled = !busy,
                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
            ) {
                Text(if (busy) "Synthesizing Local Brief..." else "Run AI Research Consensus")
            }

            if (consensus != null) {
                Surface(
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
                ) {
                    Text(
                        text = "${consensus.mode} · ${consensus.modelName}",
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 6.dp),
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = FontWeight.SemiBold
                    )
                }
                Text(consensus.summary, style = MaterialTheme.typography.bodySmall)
                consensus.roles.forEach { role ->
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(role.role, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.labelMedium)
                        Text(role.summary, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        if (role.citations.isNotEmpty()) {
                            Text(
                                "Evidence: ${role.citations.joinToString(", ")}",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                    }
                }
                Text(
                    consensus.disclaimer,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}
