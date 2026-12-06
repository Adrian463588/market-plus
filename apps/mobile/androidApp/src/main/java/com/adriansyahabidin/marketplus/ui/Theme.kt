package com.adriansyahabidin.marketplus.ui

import android.app.Activity
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.core.view.WindowCompat

object MarketPlusTokens {
    val Space1 = 4.dp
    val Space2 = 8.dp
    val Space3 = 12.dp
    val Space4 = 16.dp
    val Space6 = 24.dp
    val Space8 = 32.dp
    val RadiusSm = 8.dp
    val RadiusMd = 12.dp
    const val MotionFastMs = 150
    const val MotionBaseMs = 200

    fun tabular(style: TextStyle): TextStyle = style.copy(fontFeatureSettings = "tnum")
    fun upColor(dark: Boolean): Color = if (dark) MarketPlusPalette.DarkUp else MarketPlusPalette.LightUp
    fun downColor(dark: Boolean): Color = if (dark) MarketPlusPalette.DarkDown else MarketPlusPalette.LightDown
    fun warningColor(dark: Boolean): Color = if (dark) MarketPlusPalette.DarkWarning else MarketPlusPalette.LightWarning
    fun errorContainer(dark: Boolean): Color = if (dark) Color(0xFF3D1E26) else MarketPlusPalette.PastelRose
    fun warningContainer(dark: Boolean): Color = if (dark) Color(0xFF382B14) else MarketPlusPalette.PastelAmber
}

object MarketPlusPalette {
    val LightBg = Color(0xFFF7F8FC)
    val LightSurface = Color(0xFFFFFFFF)
    val LightSurfaceAlt = Color(0xFFF1F4FA)
    val LightBorder = Color(0xFFDCE3EF)
    val LightInk = Color(0xFF17243B)
    val LightMuted = Color(0xFF53647A)
    val LightAccent = Color(0xFF3455A4)
    val PastelBlue = Color(0xFFE4ECFF)
    val PastelMint = Color(0xFFE3F4EE)
    val PastelLavender = Color(0xFFEEE8FA)
    val PastelRose = Color(0xFFFCE8EA)
    val LightUp = Color(0xFF16734D)
    val LightDown = Color(0xFFB13A48)
    val LightWarning = Color(0xFF9A6200)
    val PastelAmber = Color(0xFFFDF2DC)

    val DarkBg = Color(0xFF111827)
    val DarkSurface = Color(0xFF1B2535)
    val DarkSurfaceAlt = Color(0xFF222E42)
    val DarkBorder = Color(0xFF2E3C54)
    val DarkInk = Color(0xFFE7EDF7)
    val DarkMuted = Color(0xFF9AA8BE)
    val DarkAccent = Color(0xFF6E95F5)
    val DarkUp = Color(0xFF34C38F)
    val DarkDown = Color(0xFFF06A78)
    val DarkWarning = Color(0xFFF2B84B)
}

private val LightColors = lightColorScheme(
    primary = MarketPlusPalette.LightAccent,
    onPrimary = Color.White,
    primaryContainer = MarketPlusPalette.PastelBlue,
    onPrimaryContainer = MarketPlusPalette.LightInk,
    secondaryContainer = MarketPlusPalette.PastelMint,
    tertiaryContainer = MarketPlusPalette.PastelLavender,
    background = MarketPlusPalette.LightBg,
    onBackground = MarketPlusPalette.LightInk,
    surface = MarketPlusPalette.LightSurface,
    onSurface = MarketPlusPalette.LightInk,
    surfaceVariant = MarketPlusPalette.LightSurfaceAlt,
    onSurfaceVariant = MarketPlusPalette.LightMuted,
    outline = MarketPlusPalette.LightBorder,
    error = MarketPlusPalette.LightDown,
)

private val DarkColors = darkColorScheme(
    primary = MarketPlusPalette.DarkAccent,
    onPrimary = Color(0xFF0B1220),
    primaryContainer = Color(0xFF1E2D4D),
    onPrimaryContainer = MarketPlusPalette.DarkInk,
    secondaryContainer = Color(0xFF17372D),
    tertiaryContainer = Color(0xFF292242),
    background = MarketPlusPalette.DarkBg,
    onBackground = MarketPlusPalette.DarkInk,
    surface = MarketPlusPalette.DarkSurface,
    onSurface = MarketPlusPalette.DarkInk,
    surfaceVariant = MarketPlusPalette.DarkSurfaceAlt,
    onSurfaceVariant = MarketPlusPalette.DarkMuted,
    outline = MarketPlusPalette.DarkBorder,
    error = MarketPlusPalette.DarkDown,
)

@Composable
fun MarketPlusTheme(darkTheme: Boolean, content: @Composable () -> Unit) {
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as? Activity)?.window
            if (window != null) {
                val controller = WindowCompat.getInsetsController(window, view)
                controller.isAppearanceLightStatusBars = !darkTheme
                controller.isAppearanceLightNavigationBars = !darkTheme
            }
        }
    }
    MaterialTheme(
        colorScheme = if (darkTheme) DarkColors else LightColors,
        content = content
    )
}
