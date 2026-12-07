package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.AppLocale

internal enum class MobileConceptKey(val shortLabel: String) {
    RSI("RSI?"),
    CVD("CVD / Depth?"),
    BROKER_SUMMARY("Broker Summary?"),
    SENTIMENT("Sentiment?"),
}

private data class MobileConceptDoc(
    val title: String,
    val simple: String,
    val technical: String,
    val limitation: String,
    val sourceRef: String,
)

private fun mobileConceptDoc(key: MobileConceptKey, locale: AppLocale): MobileConceptDoc {
    val id = locale == AppLocale.ID
    return when (key) {
        MobileConceptKey.RSI -> MobileConceptDoc(
            title = "Relative Strength Index (RSI)",
            simple = if (id) {
                "RSI membandingkan kenaikan dan penurunan penutupan terbaru pada skala 0 sampai 100. Angka di atas 70 muncul saat reli panjang, sedangkan di bawah 30 muncul setelah penurunan tajam."
            } else {
                "RSI compares recent upward closes against downward closes on a 0 to 100 scale. Readings near 70 follow sustained rallies, while readings near 30 follow sharp drops."
            },
            technical = "Wilder smoothing: avg_gain_t = (avg_gain_{t-1} * (n - 1) + gain_t) / n, RS = avg_gain / avg_loss, RSI = 100 - 100 / (1 + RS). Flat closes return 50.0.",
            limitation = if (id) {
                "Angka jenuh beli atau jenuh jual bisa bertahan lama dan tidak menjamin pembalikan harga."
            } else {
                "Overbought or oversold levels can stay pinned in trends and do not guarantee reversals."
            },
            sourceRef = "crates/indicators/src/lib.rs · rsi"
        )
        MobileConceptKey.CVD -> MobileConceptDoc(
            title = "CVD & Order-Book Imbalance",
            simple = if (id) {
                "CVD menjumlahkan volume beli agresif dikurangi jual agresif pada transaksi terbaru. Order-book imbalance membandingkan kedalaman antrean beli vs jual di dekat harga sekarang."
            } else {
                "CVD sums aggressive market buys minus market sells across recent trades. Order-book imbalance compares visible bid size against ask size near the current spread."
            },
            technical = "CVD = sum(is_buyer_maker ? -qty : +qty). Imbalance = (bid_depth - ask_depth) / (bid_depth + ask_depth) in [-1, +1] via OrderBookReconstructor.",
            limitation = if (id) {
                "Mencerminkan aktivitas di satu bursa publik saat ini dan tidak membuktikan niat pelaku pasar."
            } else {
                "Describes activity on one public venue window; resting limit orders can cancel within milliseconds."
            },
            sourceRef = "crates/flow/src/lib.rs · compute_trade_cvd"
        )
        MobileConceptKey.BROKER_SUMMARY -> MobileConceptDoc(
            title = "IDX Broker Summary & Bandarmology Proxies",
            simple = if (id) {
                "Ringkasan broker mengurutkan sekuritas berdasarkan nilai beli atau jual bersih serta mengukur konsentrasi pembeli teratas."
            } else {
                "Broker summary ranks brokerage firms by net buy or sell rupiah value and measures top-buyer concentration."
            },
            technical = "net = buy_value - sell_value; HHI = sum((buy_value_i / gross_buy_sum)^2); score = 100 * (0.75 * skew_top3 + 0.25 * foreign_flow_norm).",
            limitation = if (id) {
                "Satu kode broker menggabungkan banyak nasabah sehingga tidak membuktikan pemilik manfaat."
            } else {
                "Broker codes aggregate many client accounts and cannot identify beneficial owners."
            },
            sourceRef = "crates/flow/src/lib.rs · analyze_broker_flow"
        )
        MobileConceptKey.SENTIMENT -> MobileConceptDoc(
            title = "News Sentiment & Abstention",
            simple = if (id) {
                "Aplikasi membaca berita RSS publik secara lokal dan menahan ringkasan AI jika berita tidak tersedia untuk simbol tersebut."
            } else {
                "Market Plus indexes public RSS headlines locally and withholds AI prose whenever zero matching headlines are stored."
            },
            technical = "RSS items deduplicated via SHA-256 into SQLite FTS5; Ollama citations and numbers are validated against retrieved evidence.",
            limitation = if (id) {
                "Feed Yahoo RSS sering kosong untuk saham .JK sehingga aplikasi tampil apa adanya (abstain)."
            } else {
                "Yahoo RSS often returns 0 items for .JK equities; Market Plus abstains rather than guessing."
            },
            sourceRef = "crates/market-data/src/news.rs · crates/retrieval/src/lib.rs"
        )
    }
}

@Composable
internal fun ConceptHelpChipButton(
    concept: MobileConceptKey,
    onOpen: (MobileConceptKey) -> Unit,
) {
    OutlinedButton(
        onClick = { onOpen(concept) },
        modifier = Modifier
            .defaultMinSize(minWidth = 48.dp, minHeight = 48.dp)
            .semantics { contentDescription = "Explain concept: ${concept.shortLabel}" },
        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp)
    ) {
        Text(concept.shortLabel, style = MaterialTheme.typography.labelMedium)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun ConceptHelpSheet(
    concept: MobileConceptKey,
    locale: AppLocale,
    onDismiss: () -> Unit,
) {
    val doc = mobileConceptDoc(concept, locale)
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text(
                doc.title,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.semantics { heading() }
            )
            Surface(
                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f),
                shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
            ) {
                Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(
                        if (locale == AppLocale.ID) "Penjelasan Sederhana" else "Simple explanation",
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = FontWeight.Bold
                    )
                    Text(doc.simple, style = MaterialTheme.typography.bodySmall)
                }
            }
            Surface(
                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f),
                shape = RoundedCornerShape(MarketPlusTokens.RadiusSm)
            ) {
                Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(
                        if (locale == AppLocale.ID) "Penjelasan Teknis & Rumus" else "Technical explanation",
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = FontWeight.Bold
                    )
                    Text(doc.technical, style = MarketPlusTokens.tabular(MaterialTheme.typography.bodySmall))
                }
            }
            Text(
                text = (if (locale == AppLocale.ID) "Batasan: " else "Limitations: ") + doc.limitation,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Text(
                text = doc.sourceRef,
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Button(
                onClick = onDismiss,
                modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
            ) {
                Text("Close")
            }
            Spacer(modifier = Modifier.height(8.dp))
        }
    }
}
