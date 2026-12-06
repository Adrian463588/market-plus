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

data class LiveEquityCard(
    val symbol: String,
    val asOfDate: String,
    val barsCount: Int,
    val latestClose: Double,
    val latestVolume: Double,
    val rating: String,
    val ratingScore: Double,
    val peRatio: Double?,
    val pbRatio: Double?,
    val roePct: Double?,
    val netMarginPct: Double?,
    val signal: String,
    val confidence: Double,
    val entryLow: Double,
    val entryHigh: Double,
    val stopLoss: Double,
    val target1: Double,
    val target2: Double,
    val rr1: Double,
    val rr2: Double,
    val indicatorsSummary: String,
)

data class LiveCryptoCard(
    val symbol: String,
    val spotPrice: Double,
    val markPrice: Double?,
    val cvdNet: Double,
    val cvdBias: String,
    val tradeCount: Int,
    val spreadBps: Double,
    val obImbalancePct: Double,
    val valPrice: Double,
    val pocPrice: Double,
    val vahPrice: Double,
    val openInterest: Double?,
    val oiDeltaPct: Double?,
    val fundingPct: Double?,
    val wyckoffPhase: String,
    val accRange: String,
    val distRange: String,
    val direction: String,
    val entryRange: String,
    val stopLoss: Double,
    val tp1: Double,
    val tp2: Double,
    val rrSummary: String,
    val disclaimer: String,
)

data class LiveForexCard(
    val pair: String,
    val asOf: String,
    val barsCount: Int,
    val lastClose: Double,
    val direction: String,
    val confidence: Double,
    val entryPrice: Double,
    val stopLoss: Double,
    val stopPips: Double,
    val tp1: Double,
    val tp1Pips: Double,
    val tp2: Double,
    val tp2Pips: Double,
    val spreadPips: Double,
    val indicatorsSummary: String,
    val replaySummary: String,
)

data class MobilePatternMarker(
    val barIndex: Int,
    val name: String,
    val signal: String?,
    val category: String,
    val channelPoints: List<Pair<Int, Double>> = emptyList(),
)

data class MobileUiState(
    val tab: MobileNavTab = MobileNavTab.Markets,
    val locale: AppLocale = AppLocale.EN,
    val darkTheme: Boolean = false,
    val loading: Boolean = false,
    val liveBusy: Boolean = false,
    val offlineMode: Boolean = false,
    val errorMessage: String? = null,
    val statusMessage: String? = null,
    val instruments: List<MobileInstrument> = emptyList(),
    val selectedKey: String = "BINANCE:BTCUSDT:crypto:USDT",
    val interval: String = "1d",
    val bars: List<MobileBar> = emptyList(),
    val ma7: List<Double?> = emptyList(),
    val ma30: List<Double?> = emptyList(),
    val ma50: List<Double?> = emptyList(),
    val patterns: List<MobilePatternMarker> = emptyList(),
    val signal: MobileSignal? = null,
    val explanation: MobileExplanation? = null,
    val liveEquity: LiveEquityCard? = null,
    val liveCrypto: LiveCryptoCard? = null,
    val liveForex: LiveForexCard? = null,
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
