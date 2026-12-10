package com.adriansyahabidin.marketplus.ui

import android.graphics.Paint
import android.graphics.Typeface
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.adriansyahabidin.marketplus.shared.*
import java.time.Instant
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import kotlin.math.abs
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

private fun formatAxisPrice(v: Double): String {
    val absV = abs(v)
    return when {
        absV >= 1000.0 -> "%,.0f".format(v)
        absV >= 10.0 -> "%.2f".format(v)
        absV >= 0.1 -> "%.4f".format(v)
        else -> "%.5f".format(v)
    }
}

private fun parseColorHex(hex: String): Color {
    return runCatching { Color(android.graphics.Color.parseColor(hex)) }
        .getOrElse { Color(0xFF38BDF8) }
}

private fun pointToSegmentDist(p: Offset, a: Offset, b: Offset): Float {
    val dx = b.x - a.x
    val dy = b.y - a.y
    val lenSq = dx * dx + dy * dy
    if (lenSq < 1e-4f) return hypot(p.x - a.x, p.y - a.y)
    val t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / lenSq).coerceIn(0f, 1f)
    val projX = a.x + t * dx
    val projY = a.y + t * dy
    return hypot(p.x - projX, p.y - projY)
}

private data class ChartPaneLayout(
    val priceH: Float,
    val volTop: Float,
    val volH: Float,
    val rsiTop: Float,
    val rsiH: Float,
)

private fun computePaneLayout(
    totalPlotH: Float,
    hasVol: Boolean,
    hasRsi: Boolean,
): ChartPaneLayout = when {
    hasVol && hasRsi -> ChartPaneLayout(
        priceH = totalPlotH * 0.62f,
        volTop = totalPlotH * 0.65f,
        volH = totalPlotH * 0.14f,
        rsiTop = totalPlotH * 0.82f,
        rsiH = (totalPlotH - totalPlotH * 0.82f).coerceAtLeast(14f),
    )
    !hasVol && hasRsi -> ChartPaneLayout(
        priceH = totalPlotH * 0.74f,
        volTop = 0f,
        volH = 0f,
        rsiTop = totalPlotH * 0.78f,
        rsiH = (totalPlotH - totalPlotH * 0.78f).coerceAtLeast(16f),
    )
    hasVol && !hasRsi -> ChartPaneLayout(
        priceH = totalPlotH * 0.80f,
        volTop = totalPlotH * 0.84f,
        volH = (totalPlotH - totalPlotH * 0.84f).coerceAtLeast(10f),
        rsiTop = 0f,
        rsiH = 0f,
    )
    else -> ChartPaneLayout(
        priceH = totalPlotH * 0.98f,
        volTop = 0f,
        volH = 0f,
        rsiTop = 0f,
        rsiH = 0f,
    )
}

@Composable
fun InteractiveChartCanvas(
    bars: List<MobileBar>,
    interval: String,
    chartStyle: MobileChartStyle,
    chartKey: String = "",
    ma7: List<Double?> = emptyList(),
    ma20: List<Double?> = emptyList(),
    ma30: List<Double?> = emptyList(),
    ma45: List<Double?> = emptyList(),
    ma50: List<Double?> = emptyList(),
    rsi14: List<Double?> = emptyList(),
    showMa: Boolean = true,
    showRsi: Boolean = true,
    showVolume: Boolean = true,
    planLevels: List<Triple<String, Double, Color>> = emptyList(),
    patterns: List<MobilePatternMarker> = emptyList(),
    drawings: List<MobileDrawing> = emptyList(),
    activeTool: MobileDrawingTool = MobileDrawingTool.NONE,
    selectedDrawingId: String? = null,
    magnetSnap: Boolean = true,
    fitTrigger: Int = 0,
    darkTheme: Boolean = false,
    modifier: Modifier = Modifier,
    onSelectDrawing: (String?) -> Unit = {},
    onCommitNewDrawing: (MobileDrawingTool, List<MobileDrawingAnchor>, String?) -> Unit = { _, _, _ -> },
    onUpdateDrawing: (MobileDrawing, Boolean) -> Unit = { _, _ -> },
) {
    val hasRsi = showRsi && rsi14.any { it != null }
    var zoom by remember(chartKey, interval, fitTrigger) { mutableFloatStateOf(1f) }
    var panBars by remember(chartKey, interval, fitTrigger) { mutableFloatStateOf(0f) }
    var crosshairIdx by remember(chartKey, interval, fitTrigger) { mutableStateOf<Int?>(null) }

    var draftAnchors by remember(activeTool) { mutableStateOf<List<MobileDrawingAnchor>>(emptyList()) }
    var livePreviewAnchor by remember(activeTool) { mutableStateOf<MobileDrawingAnchor?>(null) }
    var brushPoints by remember(activeTool) { mutableStateOf<List<MobileDrawingAnchor>>(emptyList()) }

    val upColor = if (darkTheme) MarketPlusPalette.DarkUp else MarketPlusPalette.LightUp
    val downColor = if (darkTheme) MarketPlusPalette.DarkDown else MarketPlusPalette.LightDown
    val gridColor = if (darkTheme) MarketPlusPalette.DarkBorder else MarketPlusPalette.LightBorder
    val axisTextColor = if (darkTheme) Color(0xFF9AA8BE) else Color(0xFF53647A)

    val count = max(12, (bars.size / zoom).roundToInt()).coerceAtMost(max(1, bars.size))
    val maxStart = (bars.size - count).coerceAtLeast(0)
    val startIdx = (maxStart - panBars.roundToInt()).coerceIn(0, maxStart)
    val endIdx = (startIdx + count).coerceAtMost(bars.size)
    val slice = if (bars.isNotEmpty()) bars.subList(startIdx, endIdx) else emptyList()

    val minLow = slice.minOfOrNull { it.low } ?: 0.0
    val maxHigh = slice.maxOfOrNull { it.high } ?: 1.0
    val pad = ((maxHigh - minLow) * 0.06).coerceAtLeast(1e-6)
    val yMin = minLow - pad
    val yMax = maxHigh + pad
    val priceRange = (yMax - yMin).coerceAtLeast(1e-6)

    val crossBar = crosshairIdx?.let { slice.getOrNull(it) } ?: slice.lastOrNull()

    Surface(
        modifier = modifier.semantics {
            contentDescription = "Interactive touch candlestick chart with ${bars.size} bars"
        },
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
        shape = RoundedCornerShape(12.dp)
    ) {
        Box(modifier = Modifier.fillMaxSize()) {
            Canvas(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(start = 6.dp, top = 28.dp, end = 6.dp, bottom = 4.dp)
                    .pointerInput(
                        activeTool,
                        selectedDrawingId,
                        drawings,
                        bars,
                        chartKey,
                        interval,
                        startIdx,
                        endIdx,
                        yMin,
                        yMax,
                        magnetSnap,
                        showVolume,
                        hasRsi
                    ) {
                        if (slice.isEmpty()) return@pointerInput
                        val rightAxisW = 68.dp.toPx()
                        val bottomAxisH = 22.dp.toPx()
                        val plotW = (size.width - rightAxisW).coerceAtLeast(40f)
                        val totalPlotH = (size.height - bottomAxisH).coerceAtLeast(40f)
                        val priceH = computePaneLayout(totalPlotH, showVolume, hasRsi).priceH
                        val stepX = plotW / slice.size.coerceAtLeast(1)
                        val handleHitRadius = 32.dp.toPx()

                        fun worldToPx(anchor: MobileDrawingAnchor): Offset {
                            val x = if (slice.size <= 1 || slice.last().openTs == slice.first().openTs) {
                                plotW * 0.5f
                            } else {
                                val exactIdx = slice.indexOfFirst { it.openTs == anchor.ts }
                                if (exactIdx >= 0) {
                                    exactIdx * stepX + stepX / 2f
                                } else {
                                    val firstTs = slice.first().openTs.toDouble()
                                    val lastTs = slice.last().openTs.toDouble()
                                    val ratio = (anchor.ts.toDouble() - firstTs) / (lastTs - firstTs)
                                    (ratio * (slice.size - 1) * stepX + stepX / 2f).toFloat()
                                }
                            }
                            val y = ((yMax - anchor.price) / priceRange * priceH).toFloat()
                            return Offset(x, y)
                        }

                        fun pxToWorld(pos: Offset): MobileDrawingAnchor {
                            val clampedX = pos.x.coerceIn(0f, plotW)
                            val clampedY = pos.y.coerceIn(0f, priceH)
                            val relIdx = (clampedX / stepX).toInt().coerceIn(0, slice.lastIndex)
                            var ts = slice[relIdx].openTs
                            var price = yMax - (clampedY / priceH) * priceRange
                            if (magnetSnap) {
                                val b = slice[relIdx]
                                val ohlc = listOf(b.open, b.high, b.low, b.close)
                                val snapPrice = ohlc.minByOrNull { abs(it - price) }
                                if (snapPrice != null && abs(snapPrice - price) / priceRange < 0.06) {
                                    price = snapPrice
                                    ts = b.openTs
                                }
                            }
                            return MobileDrawingAnchor(ts = ts, price = price)
                        }

                        awaitEachGesture {
                            val firstDown = awaitFirstDown(requireUnconsumed = false)
                            val downPos = firstDown.position

                            if (activeTool != MobileDrawingTool.NONE) {
                                // Drawing mode — consume pointers and suppress pan/zoom
                                firstDown.consume()
                                val firstAnchor = pxToWorld(downPos)
                                if (activeTool == MobileDrawingTool.BRUSH) {
                                    brushPoints = listOf(firstAnchor)
                                    var lastPt = downPos
                                    while (true) {
                                        val ev = awaitPointerEvent()
                                        val ch = ev.changes.firstOrNull { it.id == firstDown.id } ?: break
                                        if (!ch.pressed) {
                                            ch.consume()
                                            break
                                        }
                                        ch.consume()
                                        if (hypot(ch.position.x - lastPt.x, ch.position.y - lastPt.y) >= 8f) {
                                            lastPt = ch.position
                                            brushPoints = brushPoints + pxToWorld(ch.position)
                                        }
                                    }
                                    if (brushPoints.size >= 2) {
                                        onCommitNewDrawing(MobileDrawingTool.BRUSH, brushPoints, null)
                                    }
                                    brushPoints = emptyList()
                                    return@awaitEachGesture
                                }

                                var lastDragPos = downPos
                                var movedDist = 0f
                                while (true) {
                                    val ev = awaitPointerEvent()
                                    val ch = ev.changes.firstOrNull { it.id == firstDown.id } ?: break
                                    if (!ch.pressed) {
                                        ch.consume()
                                        break
                                    }
                                    ch.consume()
                                    lastDragPos = ch.position
                                    movedDist = max(movedDist, hypot(lastDragPos.x - downPos.x, lastDragPos.y - downPos.y))
                                    livePreviewAnchor = pxToWorld(lastDragPos)
                                }
                                livePreviewAnchor = null
                                val endAnchor = pxToWorld(lastDragPos)

                                when (activeTool) {
                                    MobileDrawingTool.HLINE, MobileDrawingTool.VLINE -> {
                                        onCommitNewDrawing(activeTool, listOf(endAnchor), null)
                                        draftAnchors = emptyList()
                                    }
                                    MobileDrawingTool.NOTE -> {
                                        onCommitNewDrawing(activeTool, listOf(endAnchor), "Key level")
                                        draftAnchors = emptyList()
                                    }
                                    MobileDrawingTool.CHANNEL -> {
                                        if (draftAnchors.isEmpty()) {
                                            if (movedDist > 24f) {
                                                draftAnchors = listOf(firstAnchor, endAnchor)
                                            } else {
                                                draftAnchors = listOf(firstAnchor)
                                            }
                                        } else if (draftAnchors.size == 1) {
                                            draftAnchors = listOf(draftAnchors[0], endAnchor)
                                        } else {
                                            onCommitNewDrawing(activeTool, draftAnchors.take(2) + endAnchor, null)
                                            draftAnchors = emptyList()
                                        }
                                    }
                                    else -> {
                                        if (draftAnchors.isEmpty()) {
                                            if (movedDist > 24f) {
                                                onCommitNewDrawing(activeTool, listOf(firstAnchor, endAnchor), null)
                                                draftAnchors = emptyList()
                                            } else {
                                                draftAnchors = listOf(firstAnchor)
                                            }
                                        } else {
                                            onCommitNewDrawing(activeTool, listOf(draftAnchors[0], endAnchor), null)
                                            draftAnchors = emptyList()
                                        }
                                    }
                                }
                                return@awaitEachGesture
                            }

                            // Browse Mode: check if down hits an editable anchor handle of selected drawing
                            val selDrawing = drawings.firstOrNull { it.id == selectedDrawingId && !it.hidden && !it.locked }
                            if (selDrawing != null) {
                                val hitHandleIdx = selDrawing.anchors.indexOfFirst { anc ->
                                    val px = worldToPx(anc)
                                    hypot(px.x - downPos.x, px.y - downPos.y) <= handleHitRadius
                                }
                                if (hitHandleIdx >= 0) {
                                    firstDown.consume()
                                    var latestDrawing: MobileDrawing = selDrawing
                                    while (true) {
                                        val ev = awaitPointerEvent()
                                        val ch = ev.changes.firstOrNull { it.id == firstDown.id } ?: break
                                        if (!ch.pressed) {
                                            ch.consume()
                                            break
                                        }
                                        ch.consume()
                                        val nextAnc = pxToWorld(ch.position)
                                        val nextAnchors = latestDrawing.anchors.mapIndexed { idx, old ->
                                            if (idx == hitHandleIdx) nextAnc else old
                                        }
                                        latestDrawing = latestDrawing.copy(anchors = nextAnchors, updatedTs = System.currentTimeMillis())
                                        onUpdateDrawing(latestDrawing, false)
                                    }
                                    onUpdateDrawing(latestDrawing.copy(revision = latestDrawing.revision + 1), true)
                                    return@awaitEachGesture
                                }
                            }

                            // Otherwise track pinch/pan vs quick tap
                            var totalPanX = 0f
                            var moved = false
                            while (true) {
                                val ev = awaitPointerEvent()
                                if (ev.changes.all { !it.pressed }) break
                                val z = ev.calculateZoom()
                                val pan = ev.calculatePan()
                                if (abs(z - 1f) > 0.01f) {
                                    zoom = (zoom * z).coerceIn(0.8f, 8f)
                                    moved = true
                                    ev.changes.forEach { it.consume() }
                                } else if (abs(pan.x) > 1.5f || abs(pan.y) > 1.5f) {
                                    totalPanX += pan.x
                                    val barShift = pan.x / stepX.coerceAtLeast(4f)
                                    panBars = (panBars + barShift).coerceIn(0f, maxStart.toFloat())
                                    if (abs(totalPanX) > 10f) moved = true
                                    ev.changes.forEach { it.consume() }
                                }
                            }

                            if (!moved) {
                                // Quick tap: hit test drawings or set crosshair candle index
                                val tappedDrawing = drawings.lastOrNull { d ->
                                    if (d.hidden) false
                                    else {
                                        val pts = d.anchors.map { worldToPx(it) }
                                        when (d.drawingType) {
                                            "hline" -> pts.firstOrNull()?.let { abs(downPos.y - it.y) < 28f } ?: false
                                            "vline" -> pts.firstOrNull()?.let { abs(downPos.x - it.x) < 28f } ?: false
                                            "note" -> pts.firstOrNull()?.let { hypot(downPos.x - it.x, downPos.y - it.y) < 36f } ?: false
                                            else -> {
                                                pts.zipWithNext().any { (a, b) -> pointToSegmentDist(downPos, a, b) < 28f }
                                            }
                                        }
                                    }
                                }
                                if (tappedDrawing != null) {
                                    onSelectDrawing(tappedDrawing.id)
                                } else {
                                    onSelectDrawing(null)
                                    val idx = (downPos.x / stepX).toInt().coerceIn(0, slice.lastIndex)
                                    crosshairIdx = if (crosshairIdx == idx) null else idx
                                }
                            }
                        }
                    }
            ) {
                if (slice.isEmpty()) return@Canvas

                val rightAxisW = 68.dp.toPx()
                val bottomAxisH = 22.dp.toPx()
                val plotW = (size.width - rightAxisW).coerceAtLeast(40f)
                val totalPlotH = (size.height - bottomAxisH).coerceAtLeast(40f)
                val panes = computePaneLayout(totalPlotH, showVolume, hasRsi)
                val priceH = panes.priceH
                val volTop = panes.volTop
                val volH = panes.volH
                val rsiTop = panes.rsiTop
                val rsiH = panes.rsiH
                val stepX = plotW / slice.size.coerceAtLeast(1)

                val textPaint = Paint().apply {
                    isAntiAlias = true
                    color = axisTextColor.toArgb()
                    textSize = 10.dp.toPx()
                    typeface = Typeface.DEFAULT
                }

                // Gridlines + right Price Axis ticks
                val ticks = 4
                for (g in 0..ticks) {
                    val ratio = g / ticks.toFloat()
                    val gy = priceH * ratio
                    drawLine(gridColor.copy(alpha = 0.7f), Offset(0f, gy), Offset(plotW, gy), strokeWidth = 1f)
                    val tickPrice = yMax - ratio * priceRange
                    drawContext.canvas.nativeCanvas.drawText(
                        formatAxisPrice(tickPrice),
                        plotW + 6.dp.toPx(),
                        (gy + 4.dp.toPx()).coerceIn(10.dp.toPx(), priceH),
                        textPaint
                    )
                }

                // Vertical axis separator & bottom axis separator
                drawLine(gridColor, Offset(plotW, 0f), Offset(plotW, totalPlotH), strokeWidth = 1.5f)
                drawLine(gridColor, Offset(0f, totalPlotH), Offset(plotW, totalPlotH), strokeWidth = 1.5f)

                // Volume Sub-Pane
                if (showVolume && volH > 2f) {
                    val maxVol = slice.maxOfOrNull { it.volume }?.coerceAtLeast(1.0) ?: 1.0
                    slice.forEachIndexed { idx, b ->
                        val x = idx * stepX + stepX / 2f
                        val col = if (b.close >= b.open) upColor else downColor
                        val vh = ((b.volume / maxVol) * volH).toFloat().coerceAtLeast(2f)
                        val bw = max(2f, stepX * 0.62f)
                        drawRect(
                            color = col.copy(alpha = 0.38f),
                            topLeft = Offset(x - bw / 2f, volTop + volH - vh),
                            size = Size(bw, vh)
                        )
                    }
                }

                // RSI(14) Sub-Pane
                if (hasRsi && rsiH > 4f) {
                    val rsiCol = if (darkTheme) Color(0xFFA78BFA) else Color(0xFF7C3AED)
                    drawLine(
                        color = gridColor,
                        start = Offset(0f, rsiTop - 2.dp.toPx()),
                        end = Offset(plotW, rsiTop - 2.dp.toPx()),
                        strokeWidth = 1f
                    )
                    listOf(70.0, 30.0).forEach { level ->
                        val ry = rsiTop + ((100.0 - level) / 100.0 * rsiH).toFloat()
                        drawLine(
                            color = gridColor.copy(alpha = 0.85f),
                            start = Offset(0f, ry),
                            end = Offset(plotW, ry),
                            strokeWidth = 1f,
                            pathEffect = PathEffect.dashPathEffect(floatArrayOf(6f, 6f), 0f)
                        )
                    }
                    val rsiPath = Path()
                    var rsiStarted = false
                    var lastRsi: Double? = null
                    for (idx in slice.indices) {
                        val rv = rsi14.getOrNull(startIdx + idx)?.coerceIn(0.0, 100.0) ?: continue
                        lastRsi = rv
                        val x = idx * stepX + stepX / 2f
                        val y = rsiTop + ((100.0 - rv) / 100.0 * rsiH).toFloat()
                        if (!rsiStarted) {
                            rsiPath.moveTo(x, y)
                            rsiStarted = true
                        } else {
                            rsiPath.lineTo(x, y)
                        }
                    }
                    if (rsiStarted) {
                        drawPath(rsiPath, color = rsiCol, style = Stroke(width = 2.0f, cap = StrokeCap.Round))
                    }
                    drawContext.canvas.nativeCanvas.drawText(
                        "RSI 14",
                        4.dp.toPx(),
                        rsiTop + 10.dp.toPx(),
                        textPaint
                    )
                    lastRsi?.let { rv ->
                        val pillY = (rsiTop + ((100.0 - rv) / 100.0 * rsiH).toFloat())
                            .coerceIn(rsiTop + 8.dp.toPx(), rsiTop + rsiH - 8.dp.toPx())
                        drawRoundRect(
                            color = rsiCol,
                            topLeft = Offset(plotW + 2.dp.toPx(), pillY - 8.dp.toPx()),
                            size = Size(rightAxisW - 4.dp.toPx(), 16.dp.toPx())
                        )
                        val rsiPillPaint = Paint(textPaint).apply {
                            color = android.graphics.Color.WHITE
                            isFakeBoldText = true
                        }
                        drawContext.canvas.nativeCanvas.drawText(
                            "%.1f".format(rv),
                            plotW + 6.dp.toPx(),
                            pillY + 3.dp.toPx(),
                            rsiPillPaint
                        )
                    }
                }

                // Price Series: Candles / OHLC / Line
                if (chartStyle == MobileChartStyle.LINE) {
                    val path = Path()
                    slice.forEachIndexed { idx, b ->
                        val x = idx * stepX + stepX / 2f
                        val y = ((yMax - b.close) / priceRange * priceH).toFloat()
                        if (idx == 0) path.moveTo(x, y) else path.lineTo(x, y)
                    }
                    drawPath(path, color = Color(0xFF3455A4), style = Stroke(width = 2.8f, cap = StrokeCap.Round))
                } else {
                    slice.forEachIndexed { idx, b ->
                        val x = idx * stepX + stepX / 2f
                        val yHigh = ((yMax - b.high) / priceRange * priceH).toFloat()
                        val yLow = ((yMax - b.low) / priceRange * priceH).toFloat()
                        val yOpen = ((yMax - b.open) / priceRange * priceH).toFloat()
                        val yClose = ((yMax - b.close) / priceRange * priceH).toFloat()
                        val col = if (b.close >= b.open) upColor else downColor

                        drawLine(col, Offset(x, yHigh), Offset(x, yLow), strokeWidth = 2f)
                        if (chartStyle == MobileChartStyle.OHLC) {
                            val tickW = max(3f, stepX * 0.35f)
                            drawLine(col, Offset(x - tickW, yOpen), Offset(x, yOpen), strokeWidth = 2f)
                            drawLine(col, Offset(x, yClose), Offset(x + tickW, yClose), strokeWidth = 2f)
                        } else {
                            val top = min(yOpen, yClose)
                            val bodyH = max(3f, abs(yClose - yOpen))
                            val bodyW = max(2.5f, stepX * 0.64f)
                            drawRect(col, Offset(x - bodyW / 2f, top), Size(bodyW, bodyH))
                        }
                    }
                }

                // Moving Averages
                fun drawMa(series: List<Double?>, lineCol: Color) {
                    if (series.size < bars.size) return
                    val maPath = Path()
                    var started = false
                    for (idx in slice.indices) {
                        val v = series.getOrNull(startIdx + idx) ?: continue
                        val x = idx * stepX + stepX / 2f
                        val y = ((yMax - v) / priceRange * priceH).toFloat()
                        if (!started) {
                            maPath.moveTo(x, y)
                            started = true
                        } else {
                            maPath.lineTo(x, y)
                        }
                    }
                    if (started) drawPath(maPath, color = lineCol, style = Stroke(width = 2.2f))
                }
                if (showMa) {
                    drawMa(ma20, Color(0xFF6366F1))
                    drawMa(ma30, Color(0xFF3455A4))
                    drawMa(ma45, Color(0xFFF59E0B))
                    if (ma20.isEmpty() && ma45.isEmpty()) {
                        drawMa(ma7, Color(0xFF0D9488))
                        drawMa(ma50, Color(0xFFD97706))
                    }
                }

                // Optional Plan overlay (dashed Entry/Stop/TP1/TP2 lines)
                if (planLevels.isNotEmpty()) {
                    planLevels.forEach { (label, levelPrice, levelCol) ->
                        if (levelPrice.isFinite() && levelPrice >= yMin && levelPrice <= yMax) {
                            val ly = ((yMax - levelPrice) / priceRange * priceH).toFloat().coerceIn(8f, priceH - 8f)
                            drawLine(
                                color = levelCol.copy(alpha = 0.85f),
                                start = Offset(0f, ly),
                                end = Offset(plotW, ly),
                                strokeWidth = 2f,
                                pathEffect = PathEffect.dashPathEffect(floatArrayOf(10f, 6f), 0f)
                            )
                            val lblPaint = Paint(textPaint).apply {
                                color = levelCol.toArgb()
                                isFakeBoldText = true
                            }
                            drawContext.canvas.nativeCanvas.drawText(
                                "$label ${formatAxisPrice(levelPrice)}",
                                6.dp.toPx(),
                                (ly - 4.dp.toPx()).coerceAtLeast(10.dp.toPx()),
                                lblPaint
                            )
                        }
                    }
                }

                // Wolfe Wave channels + Point 5 triangles
                val latestChannel = patterns.lastOrNull { it.category == "wolfe_wave" && it.channelPoints.size == 5 }
                if (latestChannel != null) {
                    fun drawTrendLine(indices: List<Int>, lineCol: Color) {
                        val pts = indices.mapNotNull { pos ->
                            val (bIdx, px) = latestChannel.channelPoints[pos]
                            val rel = bIdx - startIdx
                            if (rel in slice.indices) {
                                Offset(rel * stepX + stepX / 2f, ((yMax - px) / priceRange * priceH).toFloat())
                            } else null
                        }
                        if (pts.size >= 2) {
                            for (k in 0 until pts.size - 1) drawLine(lineCol, pts[k], pts[k + 1], strokeWidth = 2f)
                        }
                    }
                    val chColor = if (latestChannel.signal == "BUY") Color(0xFF16A34A) else Color(0xFFDC2626)
                    drawTrendLine(listOf(0, 2, 4), chColor.copy(alpha = 0.75f))
                    drawTrendLine(listOf(1, 3), Color(0xFF64748B).copy(alpha = 0.75f))
                }
                val triHalf = max(6f, stepX * 0.5f).coerceAtMost(12f)
                patterns.filter { it.signal == "BUY" || it.signal == "SELL" }.forEach { pat ->
                    val relIdx = pat.barIndex - startIdx
                    if (relIdx in slice.indices) {
                        val b = slice[relIdx]
                        val x = relIdx * stepX + stepX / 2f
                        val triPath = Path()
                        if (pat.signal == "BUY") {
                            val baseY = (((yMax - b.low) / priceRange * priceH).toFloat() + 12f).coerceAtMost(priceH - 2f)
                            triPath.moveTo(x, baseY - triHalf * 1.4f)
                            triPath.lineTo(x - triHalf, baseY)
                            triPath.lineTo(x + triHalf, baseY)
                            triPath.close()
                            drawPath(triPath, color = Color(0xFF16A34A))
                        } else {
                            val baseY = (((yMax - b.high) / priceRange * priceH).toFloat() - 12f).coerceAtLeast(2f)
                            triPath.moveTo(x, baseY + triHalf * 1.4f)
                            triPath.lineTo(x - triHalf, baseY)
                            triPath.lineTo(x + triHalf, baseY)
                            triPath.close()
                            drawPath(triPath, color = Color(0xFFDC2626))
                        }
                    }
                }

                // Dashed Latest-Price Line + Right-Axis Highlight Pill
                val latest = slice.last()
                val lastY = ((yMax - latest.close) / priceRange * priceH).toFloat().coerceIn(8f, priceH - 8f)
                val lastCol = if (latest.close >= latest.open) upColor else downColor
                drawLine(
                    color = lastCol.copy(alpha = 0.75f),
                    start = Offset(0f, lastY),
                    end = Offset(plotW, lastY),
                    strokeWidth = 1.5f,
                    pathEffect = PathEffect.dashPathEffect(floatArrayOf(8f, 6f), 0f)
                )
                drawRoundRect(
                    color = lastCol,
                    topLeft = Offset(plotW + 2.dp.toPx(), lastY - 9.dp.toPx()),
                    size = Size(rightAxisW - 4.dp.toPx(), 18.dp.toPx())
                )
                val pillPaint = Paint(textPaint).apply {
                    color = android.graphics.Color.WHITE
                    isFakeBoldText = true
                }
                drawContext.canvas.nativeCanvas.drawText(
                    formatAxisPrice(latest.close),
                    plotW + 6.dp.toPx(),
                    lastY + 3.5.dp.toPx(),
                    pillPaint
                )

                // Bottom Time Axis Labels (3 evenly spaced timestamps)
                val isIntraday = interval.endsWith("m") || interval.endsWith("h")
                val fmt = DateTimeFormatter.ofPattern(if (isIntraday) "MM-dd HH:mm" else "yyyy-MM-dd")
                    .withZone(ZoneOffset.UTC)
                val xIndices = listOf(0, slice.size / 2, slice.lastIndex).distinct()
                xIndices.forEach { bIdx ->
                    val b = slice[bIdx]
                    val x = (bIdx * stepX + stepX / 2f).coerceIn(4.dp.toPx(), plotW - 62.dp.toPx())
                    val label = fmt.format(Instant.ofEpochMilli(b.openTs))
                    drawContext.canvas.nativeCanvas.drawText(label, x, totalPlotH + 15.dp.toPx(), textPaint)
                }

                // Crosshair lines if tapped
                crosshairIdx?.let { cIdx ->
                    if (cIdx in slice.indices) {
                        val b = slice[cIdx]
                        val cx = cIdx * stepX + stepX / 2f
                        val cy = ((yMax - b.close) / priceRange * priceH).toFloat()
                        drawLine(
                            color = axisTextColor.copy(alpha = 0.6f),
                            start = Offset(cx, 0f),
                            end = Offset(cx, priceH),
                            strokeWidth = 1.2f,
                            pathEffect = PathEffect.dashPathEffect(floatArrayOf(6f, 6f), 0f)
                        )
                        drawLine(
                            color = axisTextColor.copy(alpha = 0.6f),
                            start = Offset(0f, cy),
                            end = Offset(plotW, cy),
                            strokeWidth = 1.2f,
                            pathEffect = PathEffect.dashPathEffect(floatArrayOf(6f, 6f), 0f)
                        )
                    }
                }

                // Render Persisted Drawings + Active Draft
                fun anchorToPx(anchor: MobileDrawingAnchor): Offset {
                    val x = if (slice.size <= 1 || slice.last().openTs == slice.first().openTs) {
                        plotW * 0.5f
                    } else {
                        val exactIdx = slice.indexOfFirst { it.openTs == anchor.ts }
                        if (exactIdx >= 0) {
                            exactIdx * stepX + stepX / 2f
                        } else {
                            val firstTs = slice.first().openTs.toDouble()
                            val lastTs = slice.last().openTs.toDouble()
                            val ratio = (anchor.ts.toDouble() - firstTs) / (lastTs - firstTs)
                            (ratio * (slice.size - 1) * stepX + stepX / 2f).toFloat()
                        }
                    }
                    val y = ((yMax - anchor.price) / priceRange * priceH).toFloat()
                    return Offset(x, y)
                }

                fun renderDrawing(d: MobileDrawing, isDraft: Boolean = false) {
                    if (d.hidden || d.anchors.isEmpty()) return
                    val color = parseColorHex(d.colorHex)
                    val isSelected = d.id == selectedDrawingId
                    val pts = d.anchors.map { anchorToPx(it) }
                    val p0 = pts[0]
                    val p1 = pts.getOrElse(1) { p0 }
                    val p2 = pts.getOrNull(2)
                    val strokeW = if (isSelected) 4.5f else 3f
                    val dash = if (isDraft) PathEffect.dashPathEffect(floatArrayOf(10f, 8f), 0f) else null

                    when (d.drawingType) {
                        "hline" -> {
                            drawLine(color, Offset(0f, p0.y), Offset(plotW, p0.y), strokeWidth = strokeW, pathEffect = dash)
                        }
                        "vline" -> {
                            drawLine(color, Offset(p0.x, 0f), Offset(p0.x, priceH), strokeWidth = strokeW, pathEffect = dash)
                        }
                        "ray" -> {
                            val dx = p1.x - p0.x
                            val dy = p1.y - p0.y
                            val len = hypot(dx, dy).coerceAtLeast(1f)
                            val scale = max(plotW, priceH) * 2f / len
                            drawLine(color, p0, Offset(p0.x + dx * scale, p0.y + dy * scale), strokeWidth = strokeW, pathEffect = dash)
                        }
                        "channel" -> {
                            val offsetY = if (p2 != null) p2.y - p1.y else 42f
                            val q0 = Offset(p0.x, p0.y + offsetY)
                            val q1 = Offset(p1.x, p1.y + offsetY)
                            val fillPath = Path().apply {
                                moveTo(p0.x, p0.y)
                                lineTo(p1.x, p1.y)
                                lineTo(q1.x, q1.y)
                                lineTo(q0.x, q0.y)
                                close()
                            }
                            drawPath(fillPath, color = color.copy(alpha = 0.14f))
                            drawLine(color, p0, p1, strokeWidth = strokeW)
                            drawLine(color, q0, q1, strokeWidth = strokeW)
                            drawLine(
                                color,
                                Offset(p0.x, p0.y + offsetY / 2f),
                                Offset(p1.x, p1.y + offsetY / 2f),
                                strokeWidth = 1.8f,
                                pathEffect = PathEffect.dashPathEffect(floatArrayOf(8f, 6f), 0f)
                            )
                        }
                        "rect" -> {
                            val left = min(p0.x, p1.x)
                            val top = min(p0.y, p1.y)
                            val w = abs(p1.x - p0.x).coerceAtLeast(4f)
                            val h = abs(p1.y - p0.y).coerceAtLeast(4f)
                            drawRect(color.copy(alpha = 0.15f), Offset(left, top), Size(w, h))
                            drawRect(color, Offset(left, top), Size(w, h), style = Stroke(width = strokeW))
                        }
                        "fib" -> {
                            val lx = min(p0.x, p1.x)
                            val rx = max(p0.x, p1.x).coerceAtLeast(lx + 110f)
                            val a0 = d.anchors[0].price
                            val a1 = d.anchors.getOrElse(1) { d.anchors[0] }.price
                            val ratios = listOf(0.0, 0.236, 0.382, 0.5, 0.618, 0.786, 1.0)
                            ratios.forEach { r ->
                                val ry = (p0.y + (p1.y - p0.y) * r).toFloat()
                                val lvPrice = a0 + (a1 - a0) * r
                                drawLine(color, Offset(lx, ry), Offset(rx, ry), strokeWidth = 2f)
                                val fibPaint = Paint(textPaint).apply { setColor(color.toArgb()) }
                                drawContext.canvas.nativeCanvas.drawText(
                                    "%.1f%% (%s)".format(r * 100.0, formatAxisPrice(lvPrice)),
                                    lx + 4f,
                                    ry - 4f,
                                    fibPaint
                                )
                            }
                        }
                        "brush" -> {
                            if (pts.size >= 2) {
                                val bp = Path().apply {
                                    moveTo(pts[0].x, pts[0].y)
                                    for (k in 1 until pts.size) lineTo(pts[k].x, pts[k].y)
                                }
                                drawPath(bp, color = color, style = Stroke(width = strokeW, cap = StrokeCap.Round))
                            }
                        }
                        "note" -> {
                            drawCircle(color, radius = 6f, center = p0)
                            val label = d.note?.takeIf { it.isNotBlank() } ?: "Note"
                            val notePaint = Paint(textPaint).apply {
                                setColor(android.graphics.Color.WHITE)
                                isFakeBoldText = true
                            }
                            drawRoundRect(
                                Color(0xE60F172A),
                                topLeft = Offset(p0.x + 8f, p0.y - 16.dp.toPx()),
                                size = Size((label.length * 7.5f + 24f).coerceAtLeast(80f), 22.dp.toPx())
                            )
                            drawContext.canvas.nativeCanvas.drawText(label, p0.x + 16f, p0.y - 2.dp.toPx(), notePaint)
                        }
                        "measure" -> {
                            val left = min(p0.x, p1.x)
                            val top = min(p0.y, p1.y)
                            val w = abs(p1.x - p0.x).coerceAtLeast(4f)
                            val h = abs(p1.y - p0.y).coerceAtLeast(4f)
                            val a0 = d.anchors[0].price
                            val a1 = d.anchors.getOrElse(1) { d.anchors[0] }.price
                            val diff = a1 - a0
                            val pct = if (a0 != 0.0) (diff / a0) * 100.0 else 0.0
                            val mCol = if (diff >= 0) Color(0xFF16A34A) else Color(0xFFDC2626)
                            drawRect(mCol.copy(alpha = 0.16f), Offset(left, top), Size(w, h))
                            drawRect(mCol, Offset(left, top), Size(w, h), style = Stroke(width = 2f))
                            val lbl = "%s%.2f (%.2f%%)".format(if (diff >= 0) "+" else "", diff, pct)
                            drawRoundRect(mCol, topLeft = Offset(left, (top - 22.dp.toPx()).coerceAtLeast(2f)), size = Size(140.dp.toPx(), 18.dp.toPx()))
                            val mpPaint = Paint(textPaint).apply {
                                setColor(android.graphics.Color.WHITE)
                                isFakeBoldText = true
                            }
                            drawContext.canvas.nativeCanvas.drawText(
                                lbl,
                                left + 6.dp.toPx(),
                                (top - 9.dp.toPx()).coerceAtLeast(14.dp.toPx()),
                                mpPaint
                            )
                        }
                        else -> {
                            drawLine(color, p0, p1, strokeWidth = strokeW, pathEffect = dash)
                        }
                    }

                    if (isSelected && !isDraft) {
                        pts.forEach { sp ->
                            drawCircle(Color.White, radius = 9.dp.toPx(), center = sp)
                            drawCircle(color, radius = 9.dp.toPx(), center = sp, style = Stroke(width = 3.dp.toPx()))
                        }
                    }
                }

                drawings.forEach { renderDrawing(it, isDraft = false) }

                if (brushPoints.size >= 2) {
                    renderDrawing(
                        MobileDrawing("__brush__", "", interval, "brush", brushPoints),
                        isDraft = true
                    )
                } else if (draftAnchors.isNotEmpty()) {
                    val previewList = if (livePreviewAnchor != null) draftAnchors + livePreviewAnchor!! else draftAnchors
                    renderDrawing(
                        MobileDrawing("__draft__", "", interval, activeTool.wireName, previewList),
                        isDraft = true
                    )
                }
            }

            // Top-left compact OHLCV Crosshair / Latest Bar HUD
            crossBar?.let { b ->
                Box(
                    modifier = Modifier
                        .align(Alignment.TopStart)
                        .padding(horizontal = 10.dp, vertical = 6.dp)
                        .background(
                            MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.85f),
                            RoundedCornerShape(6.dp)
                        )
                        .padding(horizontal = 8.dp, vertical = 3.dp)
                ) {
                    Text(
                        text = "O ${formatAxisPrice(b.open)} · H ${formatAxisPrice(b.high)} · L ${formatAxisPrice(b.low)} · C ${formatAxisPrice(b.close)}",
                        style = MarketPlusTokens.tabular(MaterialTheme.typography.labelSmall),
                        fontWeight = FontWeight.Medium,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                }
            }
            if (panBars > 2f) {
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .padding(end = 74.dp, bottom = 26.dp)
                        .heightIn(min = 48.dp)
                        .widthIn(min = 48.dp)
                        .semantics { contentDescription = "Jump to latest bar" }
                        .clickable {
                            panBars = 0f
                            crosshairIdx = null
                        },
                    contentAlignment = Alignment.Center
                ) {
                    Surface(
                        shape = RoundedCornerShape(999.dp),
                        color = MaterialTheme.colorScheme.primaryContainer,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.primary.copy(alpha = 0.4f))
                    ) {
                        Text(
                            text = "Latest →",
                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.SemiBold,
                            color = MaterialTheme.colorScheme.onPrimaryContainer
                        )
                    }
                }
            }
        }
    }
}
