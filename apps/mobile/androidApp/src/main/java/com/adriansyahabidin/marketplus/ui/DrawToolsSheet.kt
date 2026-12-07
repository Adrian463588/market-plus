package com.adriansyahabidin.marketplus.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.MobileDrawing
import com.adriansyahabidin.marketplus.shared.MobileDrawingTool
import com.adriansyahabidin.marketplus.shared.MobileUiState

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
internal fun DrawToolsSheet(
    state: MobileUiState,
    onDismiss: () -> Unit,
    onToggleMagnetSnap: () -> Unit,
    onUndoDrawing: () -> Unit,
    onRedoDrawing: () -> Unit,
    onSelectDrawingTool: (MobileDrawingTool) -> Unit,
    onUpdateDrawing: (MobileDrawing, Boolean) -> Unit,
    onDeleteDrawing: (String) -> Unit,
) {
    val drawSheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = drawSheetState
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text(
                "Chart Drawing Tools",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.semantics { heading() }
            )
            FlowRow(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                OutlinedButton(
                    onClick = onToggleMagnetSnap,
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                ) {
                    Text(if (state.magnetSnap) "Snap ON" else "Snap OFF")
                }
                OutlinedButton(
                    onClick = onUndoDrawing,
                    enabled = state.undoDrawings.isNotEmpty(),
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                ) { Text("Undo") }
                OutlinedButton(
                    onClick = onRedoDrawing,
                    enabled = state.redoDrawings.isNotEmpty(),
                    modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                ) { Text("Redo") }
            }
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                MobileDrawingTool.entries.filter { it != MobileDrawingTool.NONE }.forEach { tool ->
                    val active = state.activeTool == tool
                    if (active) {
                        Button(
                            onClick = {
                                onSelectDrawingTool(MobileDrawingTool.NONE)
                                onDismiss()
                            },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text(tool.label)
                        }
                    } else {
                        OutlinedButton(
                            onClick = {
                                onSelectDrawingTool(tool)
                                onDismiss()
                            },
                            modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                        ) {
                            Text(tool.label)
                        }
                    }
                }
            }
            val sheetDrawings = state.activeDrawings()
            if (sheetDrawings.isNotEmpty()) {
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                Text(
                    "Saved Drawings (${sheetDrawings.size})",
                    style = MaterialTheme.typography.labelMedium,
                    fontWeight = FontWeight.Bold
                )
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    sheetDrawings.forEach { drw ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = "${drw.drawingType}${if (drw.hidden) " (Hidden)" else ""}${if (drw.locked) " (Locked)" else ""}",
                                style = MaterialTheme.typography.bodySmall,
                                modifier = Modifier.weight(1f)
                            )
                            TextButton(
                                onClick = { onUpdateDrawing(drw.copy(hidden = !drw.hidden, revision = drw.revision + 1), true) },
                                modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                            ) { Text(if (drw.hidden) "Show" else "Hide") }
                            TextButton(
                                onClick = { onUpdateDrawing(drw.copy(locked = !drw.locked, revision = drw.revision + 1), true) },
                                modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                            ) { Text(if (drw.locked) "Unlock" else "Lock") }
                            TextButton(
                                onClick = { onDeleteDrawing(drw.id) },
                                enabled = !drw.locked,
                                modifier = Modifier.defaultMinSize(minHeight = 48.dp)
                            ) { Text("Delete") }
                        }
                    }
                }
            }
            Spacer(modifier = Modifier.height(16.dp))
        }
    }
}
