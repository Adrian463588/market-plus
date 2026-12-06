package com.adriansyahabidin.marketplus.shared

enum class MobileNavTab {
    Markets,
    Chart,
    Research,
    Portfolio,
    Settings
}

enum class AppLocale {
    EN,
    ID
}

data class MobileInstrument(
    val canonicalKey: String,
    val venue: String,
    val symbol: String,
    val assetClass: String,
    val quoteCurrency: String,
    val name: String,
    val timezone: String,
)

data class MobileBar(
    val openTs: Long,
    val closeTs: Long,
    val open: Double,
    val high: Double,
    val low: Double,
    val close: Double,
    val volume: Double,
    val volumeKind: String,
    val providerId: String,
)

data class MobileSignal(
    val instrumentKey: String,
    val direction: String,
    val score: Int,
    val strategyVersion: String,
    val invalidationPrice: String?,
    val freshness: String,
    val reason: String,
)

data class MobileExplanation(
    val asOf: String,
    val thesis: String,
    val evidenceIds: List<String>,
    val risks: List<String>,
    val abstain: Boolean,
    val runtimeMode: String,
)

data class MobileUiState(
    val tab: MobileNavTab = MobileNavTab.Markets,
    val locale: AppLocale = AppLocale.EN,
    val darkTheme: Boolean = false,
    val loading: Boolean = false,
    val offlineMode: Boolean = false,
    val errorMessage: String? = null,
    val statusMessage: String? = null,
    val instruments: List<MobileInstrument> = emptyList(),
    val selectedKey: String = "BINANCE:BTCUSDT:crypto:USDT",
    val interval: String = "1d",
    val bars: List<MobileBar> = emptyList(),
    val signal: MobileSignal? = null,
    val explanation: MobileExplanation? = null,
    val portfolioJson: String = "",
    val killSwitchActive: Boolean = false,
    val deviceRamGb: Double = 0.0,
    val liteRtReady: Boolean = false,
)

object MobileStrings {
    fun tabLabel(tab: MobileNavTab, locale: AppLocale): String = when (locale) {
        AppLocale.EN -> when (tab) {
            MobileNavTab.Markets -> "Markets"
            MobileNavTab.Chart -> "Chart"
            MobileNavTab.Research -> "Research"
            MobileNavTab.Portfolio -> "Portfolio"
            MobileNavTab.Settings -> "Settings"
        }
        AppLocale.ID -> when (tab) {
            MobileNavTab.Markets -> "Pasar"
            MobileNavTab.Chart -> "Grafik"
            MobileNavTab.Research -> "Riset"
            MobileNavTab.Portfolio -> "Portofolio"
            MobileNavTab.Settings -> "Pengaturan"
        }
    }

    fun simulatedBanner(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "Paper Portfolio — Practice trades only; no real money is used."
        AppLocale.ID -> "Portofolio Simulasi — Transaksi latihan saja; tanpa uang riil."
    }
}
