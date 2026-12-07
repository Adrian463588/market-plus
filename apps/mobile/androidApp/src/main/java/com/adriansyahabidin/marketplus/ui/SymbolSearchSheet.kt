package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.MobileInstrument
import com.adriansyahabidin.marketplus.shared.MobileUiState

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SymbolSearchSheet(
    state: MobileUiState,
    cardBorder: BorderStroke,
    onDismiss: () -> Unit,
    onSearchQueryChange: (String) -> Unit,
    onAssetFilterChange: (String) -> Unit,
    onSelectSearchInstrument: (MobileInstrument) -> Unit,
) {
    val searchSheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = searchSheetState
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Text(
                "Select Instrument",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.semantics { heading() }
            )
            OutlinedTextField(
                value = state.searchQuery,
                onValueChange = onSearchQueryChange,
                label = { Text("Search any symbol (IDX, Crypto, FX)") },
                placeholder = { Text("BBCA, BMRI, SOLUSDT, XRPUSDT, AUDJPY...") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth()
            )
            Row(
                modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                listOf("all" to "All", "equity" to "IDX", "crypto" to "Crypto", "fx" to "FX").forEach { (af, lbl) ->
                    FilterChip(
                        selected = state.assetFilter == af,
                        onClick = { onAssetFilterChange(af) },
                        label = { Text(lbl) },
                        modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                    )
                }
            }
            val sheetItems = state.catalogRows()
            CatalogStatus(state, sheetItems.isEmpty(), onSearchQueryChange)
            LazyColumn(
                modifier = Modifier.fillMaxWidth().heightIn(max = 360.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                items(sheetItems, key = { it.canonicalKey }) { inst ->
                    Surface(
                        onClick = {
                            onSelectSearchInstrument(inst)
                            onDismiss()
                        },
                        color = if (inst.canonicalKey == state.selectedKey) {
                            MaterialTheme.colorScheme.primaryContainer
                        } else {
                            MaterialTheme.colorScheme.surface
                        },
                        shape = RoundedCornerShape(MarketPlusTokens.RadiusSm),
                        border = cardBorder,
                        modifier = Modifier.fillMaxWidth().defaultMinSize(minHeight = 48.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(inst.symbol, fontWeight = FontWeight.Bold)
                                Text(
                                    "${inst.name} · ${inst.venue}",
                                    style = MaterialTheme.typography.bodySmall,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                            Text(
                                inst.assetClass.uppercase(),
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.primary
                            )
                        }
                    }
                }
            }
            Spacer(modifier = Modifier.height(12.dp))
        }
    }
}
