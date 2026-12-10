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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.MobileForecastCard
import com.adriansyahabidin.marketplus.shared.MobileNavTab

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun QuantForecastSection(
    symbol: String,
    horizonDays: Int,
    busy: Boolean,
    forecast: MobileForecastCard?,
    darkTheme: Boolean,
    cardBorder: BorderStroke,
    onHorizonChange: (Int) -> Unit,
    onRunForecast: (Int) -> Unit,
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
