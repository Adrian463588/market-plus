package com.adriansyahabidin.marketplus.shared

enum class MobileNavTab {
    Markets,
    Chart,
    Research,
    Journal,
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
    val tickSize: String = "0.0001",
    val lotSize: String = "0.001",
    val sector: String? = null,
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
    val retrievedTs: Long = 0L,
    val priceSource: String = "",
    val idxSessionState: String? = null,
    val corporateActionsCount: Int = 0,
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
    val isWatchOnly: Boolean = false,
    val warnings: List<String> = emptyList(),
)

data class LiveCryptoCard(
    val symbol: String,
    val spotPrice: Double,
    val markPrice: Double?,
    val spotProvider: String = "",
    val spotVenue: String = "",
    val retrievedTs: Long = 0L,
    val derivativesStatus: String = "",
    val cvdNet: Double?,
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
    val isWatchOnly: Boolean = false,
    val warnings: List<String> = emptyList(),
)

data class LiveForexCard(
    val pair: String,
    val asOf: String,
    val source: String = "",
    val retrievedTs: Long = 0L,
    val volumeKind: String = "unavailable",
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
    val observedSpreadPips: Double?,
    val replaySpreadAssumptionPips: Double = 1.2,
    val indicatorsSummary: String,
    val replaySummary: String,
    val isWatchOnly: Boolean = false,
    val warnings: List<String> = emptyList(),
)

data class JournalTrackRecordCard(
    val totalLogged: Int = 0,
    val evaluatedCount: Int = 0,
    val openCount: Int = 0,
    val wins: Int = 0,
    val losses: Int = 0,
    val expiredCount: Int = 0,
    val noTradeCount: Int = 0,
    val hitRatePct: Double? = null,
    val expectancyR: Double? = null,
)

data class JournalEntryCard(
    val id: String,
    val symbol: String,
    val providerId: String,
    val direction: String,
    val entryLow: Double,
    val entryHigh: Double,
    val stopLoss: Double,
    val tp1: Double,
    val issuedAsOfTs: Long,
    val status: String,
    val realizedR: Double?,
    val sameCandleAmbiguous: Boolean = false,
)

data class ManualPositionCard(
    val id: String,
    val symbol: String,
    val side: String,
    val entryPrice: Double,
    val qty: Double,
    val status: String,
    val exitPrice: Double?,
    val notes: String,
)

data class ProviderStatusCard(
    val id: String,
    val name: String,
    val entitlement: String,
    val configured: Boolean,
    val healthy: Boolean,
    val delayLabel: String,
    val lastLatencyMs: Long?,
    val lastError: String?,
)

data class MobileNewsSentiment(
    val id: String,
    val title: String,
    val sourceName: String,
    val sourceUrl: String,
    val publishedTs: Long,
    val score: Double?,
    val uncertainty: Double?,
    val evidenceSpans: List<String> = emptyList(),
)

data class MobileModelCard(
    val modelName: String,
    val version: String,
    val trainSamples: Int,
    val testSamples: Int,
    val embargoBars: Int,
    val modelBrier: Double,
    val baselineBrier: Double,
    val modelLogLoss: Double?,
    val baselineLogLoss: Double?,
    val modelBalancedAccuracy: Double?,
    val baselineBalancedAccuracy: Double?,
    val psiDrift: Double,
)

data class MobileForecastCard(
    val instrumentKey: String,
    val horizonDays: Int,
    val modelName: String,
    val promoted: Boolean,
    val statusLabel: String,
    val spotPrice: Double,
    val q10Price: Double,
    val q50Price: Double,
    val q90Price: Double,
    val q10Ret: Double,
    val q50Ret: Double,
    val q90Ret: Double,
    val coverage80: Double,
    val pinballOos: Double,
    val pinballM0: Double,
    val pinballM1: Double,
    val foldsEvaluated: Int,
    val disclaimer: String,
    val calendarId: String = "",
    val maeOos: Double? = null,
    val rmseOos: Double? = null,
    val directionalAccuracy: Double? = null,
    val sampleCount: Int = 0,
    val regimeLabel: String = "",
)

data class MobileMaturedScoreSummary(
    val count: Int,
    val inBandCount: Int,
    val avgPinballQ50: Double?,
)

data class MobileEquityPoint(
    val ts: Long,
    val equity: Double,
    val drawdownPct: Double,
)

data class MobileBacktestTrade(
    val side: String,
    val timestamp: Long,
    val qty: Double,
    val price: Double,
    val fees: Double,
    val pnl: Double?,
)

data class MobileQuantBacktestCard(
    val strategyId: String,
    val totalReturnPct: Double,
    val sharpeRatio: Double,
    val maxDrawdownPct: Double,
    val winRatePct: Double,
    val tradeCount: Int,
    val feesPaid: Double,
    val slippagePaid: Double,
    val configHash: String,
    val engineVersion: String,
    val disclaimer: String,
    val cagrPct: Double = 0.0,
    val profitFactor: Double = 0.0,
    val equityCurve: List<MobileEquityPoint> = emptyList(),
    val trades: List<MobileBacktestTrade> = emptyList(),
)

data class MobileBrokerRow(
    val brokerCode: String,
    val investorType: String,
    val buyValue: Double,
    val sellValue: Double,
    val netValue: Double,
)

data class MobileBrokerFlowSummary(
    val windowSessions: Int,
    val phaseLabel: String,
    val bandarmologyScore: Double,
    val skewTop3: Double,
    val hhiConcentration: Double,
    val foreignNetValue: Double,
    val topBuyers: List<MobileBrokerRow> = emptyList(),
    val topSellers: List<MobileBrokerRow> = emptyList(),
    val disclaimer: String = "",
)

data class MobileFundamentalDetail(
    val periodEnd: String,
    val rating: String,
    val score: Double,
    val peRatio: Double? = null,
    val pbRatio: Double? = null,
    val roePct: Double? = null,
    val nimPct: Double? = null,
    val nplPct: Double? = null,
    val carPct: Double? = null,
    val ldrPct: Double? = null,
    val casaPct: Double? = null,
    val netMarginPct: Double? = null,
    val reconciled: Boolean = false,
    val drivers: List<String> = emptyList(),
    val sourceUrl: String = "",
)

data class MobileSentimentBreakdown(
    val total: Int,
    val bullishCount: Int,
    val neutralCount: Int,
    val bearishCount: Int,
    val avgScore: Double?,
    val drivers: List<String> = emptyList(),
)

object MobileSentimentCalculator {
    fun summarize(news: List<MobileNewsSentiment>): MobileSentimentBreakdown {
        if (news.isEmpty()) {
            return MobileSentimentBreakdown(0, 0, 0, 0, null, emptyList())
        }
        var bull = 0
        var neut = 0
        var bear = 0
        val scores = mutableListOf<Double>()
        val drivers = LinkedHashSet<String>()
        for (item in news) {
            val s = item.score
            if (s != null) {
                scores.add(s)
                when {
                    s > 0.10 -> bull += 1
                    s < -0.10 -> bear += 1
                    else -> neut += 1
                }
            } else {
                neut += 1
            }
            item.evidenceSpans.forEach { span ->
                val cleaned = span.trim()
                if (cleaned.isNotEmpty() && drivers.size < 5) drivers.add(cleaned)
            }
        }
        return MobileSentimentBreakdown(
            total = news.size,
            bullishCount = bull,
            neutralCount = neut,
            bearishCount = bear,
            avgScore = if (scores.isNotEmpty()) scores.average() else null,
            drivers = drivers.toList(),
        )
    }
}

data class MobileAiRoleBrief(
    val role: String,
    val summary: String,
    val citations: List<String>,
)

data class MobileAiConsensusCard(
    val verdict: String,
    val mode: String,
    val modelName: String,
    val summary: String,
    val roles: List<MobileAiRoleBrief>,
    val disclaimer: String,
)

data class MobileParsedCommand(
    val symbolQuery: String?,
    val mnemonic: String,
    val arg: String?,
)

object MobileCommandParser {
    private val mnemonics = setOf("GP", "DES", "FC", "BT", "AI", "BRIEF", "JRN", "FA", "N")

    private fun cleanToken(tok: String): String =
        tok.trim().uppercase().removeSuffix(".JK").removeSuffix("=X").replace("/", "")

    fun parse(input: String): MobileParsedCommand? {
        val trimmed = input.trim()
        if (trimmed.isEmpty()) return null
        val tokens = trimmed.split(Regex("\\s+"))
        val first = tokens[0].uppercase()
        if (first in mnemonics) {
            return MobileParsedCommand(
                symbolQuery = null,
                mnemonic = first,
                arg = tokens.drop(1).joinToString(" ").ifBlank { null },
            )
        }
        val sym = cleanToken(tokens[0]).ifBlank { null }
        if (tokens.size == 1) {
            return MobileParsedCommand(symbolQuery = sym, mnemonic = "GP", arg = null)
        }
        val second = tokens[1].uppercase()
        return if (second in mnemonics) {
            MobileParsedCommand(
                symbolQuery = sym,
                mnemonic = second,
                arg = tokens.drop(2).joinToString(" ").ifBlank { null },
            )
        } else {
            MobileParsedCommand(symbolQuery = sym, mnemonic = "GP", arg = tokens.drop(1).joinToString(" ").ifBlank { null })
        }
    }
}

enum class UiErrorKind {
    Offline,
    RateLimited,
    Server,
    Parse,
    Unknown
}

data class UiError(
    val kind: UiErrorKind,
    val title: String,
    val message: String,
    val technicalDetails: String? = null,
)

object UiErrorMapper {
    fun fromThrowable(t: Throwable, locale: AppLocale = AppLocale.EN): UiError {
        val raw = (t.message ?: "").trim()
        val lower = raw.lowercase()
        val kind = when {
            lower.contains("429") || lower.contains("rate limit") || lower.contains("too many requests") -> UiErrorKind.RateLimited
            lower.contains("500") || lower.contains("502") || lower.contains("503") || lower.contains("504") || lower.contains("http 5") -> UiErrorKind.Server
            lower.contains("json") || lower.contains("parse") || lower.contains("decode") -> UiErrorKind.Parse
            lower.contains("error sending request") ||
                lower.contains("network") ||
                lower.contains("timeout") ||
                lower.contains("timed out") ||
                lower.contains("dns") ||
                lower.contains("failed to connect") ||
                lower.contains("unable to resolve") ||
                lower.contains("connection") -> UiErrorKind.Offline
            else -> UiErrorKind.Unknown
        }
        val cleanTech = raw.removePrefix("msg=").trim().ifEmpty { t::class.simpleName ?: "UnknownError" }
        return when (locale) {
            AppLocale.EN -> when (kind) {
                UiErrorKind.Offline -> UiError(
                    kind = kind,
                    title = "Could not reach live market data",
                    message = "Check your internet connection and tap Retry.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.RateLimited -> UiError(
                    kind = kind,
                    title = "Provider request limit reached",
                    message = "Wait a few seconds before trying again.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.Server -> UiError(
                    kind = kind,
                    title = "Market feed is temporarily unavailable",
                    message = "The upstream provider returned a server error. Tap Retry shortly.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.Parse -> UiError(
                    kind = kind,
                    title = "Unexpected market response format",
                    message = "Unable to read the provider response right now. Tap Retry.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.Unknown -> UiError(
                    kind = kind,
                    title = "Action could not be completed",
                    message = "Please try again or open Details for diagnostic info.",
                    technicalDetails = cleanTech
                )
            }
            AppLocale.ID -> when (kind) {
                UiErrorKind.Offline -> UiError(
                    kind = kind,
                    title = "Gagal terhubung ke data pasar",
                    message = "Periksa koneksi internet Anda lalu ketuk Coba Lagi.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.RateLimited -> UiError(
                    kind = kind,
                    title = "Batas permintaan tercapai",
                    message = "Tunggu beberapa detik sebelum mencoba lagi.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.Server -> UiError(
                    kind = kind,
                    title = "Sumber data sedang bermasalah",
                    message = "Server penyedia data mengembalikan galat sementara. Ketuk Coba Lagi.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.Parse -> UiError(
                    kind = kind,
                    title = "Format respons tidak sesuai",
                    message = "Data yang diterima tidak dapat dibaca. Silakan coba lagi.",
                    technicalDetails = cleanTech
                )
                UiErrorKind.Unknown -> UiError(
                    kind = kind,
                    title = "Permintaan belum dapat diproses",
                    message = "Silakan coba lagi atau lihat Detail untuk informasi teknis.",
                    technicalDetails = cleanTech
                )
            }
        }
    }
}

data class MobilePatternMarker(
    val barIndex: Int,
    val name: String,
    val signal: String?,
    val category: String,
    val channelPoints: List<Pair<Int, Double>> = emptyList(),
)

data class MobileQuote(
    val instrumentKey: String,
    val price: Double,
    val changePct24h: Double? = null,
    val providerId: String = "",
    val marketState: String = "LIVE",
    val asOfTs: Long = 0L,
)

enum class MobileDrawingTool(val wireName: String, val label: String) {
    NONE("none", "Pan"),
    TRENDLINE("trendline", "Trendline"),
    HLINE("hline", "H-Line"),
    VLINE("vline", "V-Line"),
    RAY("ray", "Ray"),
    CHANNEL("channel", "Channel"),
    RECT("rect", "Rectangle"),
    FIB("fib", "Fib Retracement"),
    BRUSH("brush", "Brush"),
    NOTE("note", "Note"),
    MEASURE("measure", "Measure");

    companion object {
        fun fromWire(wire: String): MobileDrawingTool =
            entries.firstOrNull { it.wireName == wire } ?: TRENDLINE
    }
}

enum class MobileChartStyle(val label: String) {
    CANDLES("Candles"),
    OHLC("OHLC"),
    LINE("Line")
}

data class MobileDrawingAnchor(
    val ts: Long,
    val price: Double,
)

data class MobileDrawing(
    val id: String,
    val instrumentKey: String,
    val interval: String,
    val drawingType: String,
    val anchors: List<MobileDrawingAnchor>,
    val colorHex: String = "#38BDF8",
    val note: String? = null,
    val locked: Boolean = false,
    val hidden: Boolean = false,
    val zOrder: Int = 1,
    val revision: Int = 1,
    val updatedTs: Long = 0L,
)

enum class MobileMarketSort(val label: String) {
    DEFAULT("Default"),
    CHANGE_DESC("% Move"),
    PRICE_DESC("Price")
}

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
    val rangeCode: String = "6M",
    val chartStyle: MobileChartStyle = MobileChartStyle.CANDLES,
    val searchQuery: String = "",
    val assetFilter: String = "all",
    val marketSort: MobileMarketSort = MobileMarketSort.DEFAULT,
    val searchResults: List<MobileInstrument> = emptyList(),
    val searching: Boolean = false,
    val searchFailed: Boolean = false,
    val bars: List<MobileBar> = emptyList(),
    val ma7: List<Double?> = emptyList(),
    val ma20: List<Double?> = emptyList(),
    val ma30: List<Double?> = emptyList(),
    val ma45: List<Double?> = emptyList(),
    val ma50: List<Double?> = emptyList(),
    val rsi14: List<Double?> = emptyList(),
    val showMa: Boolean = true,
    val showRsi: Boolean = true,
    val showVolume: Boolean = true,
    val showPlanOnChart: Boolean = false,
    val patterns: List<MobilePatternMarker> = emptyList(),
    val signal: MobileSignal? = null,
    val explanation: MobileExplanation? = null,
    val liveEquity: LiveEquityCard? = null,
    val liveCrypto: LiveCryptoCard? = null,
    val liveForex: LiveForexCard? = null,
    val quoteByKey: Map<String, MobileQuote> = emptyMap(),
    val drawingsByKey: Map<String, List<MobileDrawing>> = emptyMap(),
    val activeTool: MobileDrawingTool = MobileDrawingTool.NONE,
    val selectedDrawingId: String? = null,
    val magnetSnap: Boolean = true,
    val fullscreenChart: Boolean = false,
    val undoDrawings: List<List<MobileDrawing>> = emptyList(),
    val redoDrawings: List<List<MobileDrawing>> = emptyList(),
    val equityByKey: Map<String, LiveEquityCard> = emptyMap(),
    val cryptoByKey: Map<String, LiveCryptoCard> = emptyMap(),
    val forexByKey: Map<String, LiveForexCard> = emptyMap(),
    val signalByKey: Map<String, MobileSignal> = emptyMap(),
    val statusByKey: Map<String, String> = emptyMap(),
    val errorByKey: Map<String, UiError> = emptyMap(),
    val newsByKey: Map<String, List<MobileNewsSentiment>> = emptyMap(),
    val modelCardByKey: Map<String, MobileModelCard> = emptyMap(),
    val forecastHorizon: Int = 7,
    val forecastBusy: Boolean = false,
    val forecastByKey: Map<String, MobileForecastCard> = emptyMap(),
    val commandInput: String = "",
    val maturedScoresByKey: Map<String, MobileMaturedScoreSummary> = emptyMap(),
    val backtestStrategyId: String = "sma-cross",
    val backtestFeeBps: String = "15",
    val backtestSlippageBps: String = "5",
    val backtestLookbackDays: Int = 365,
    val backtestBusy: Boolean = false,
    val backtestByKey: Map<String, MobileQuantBacktestCard> = emptyMap(),
    val aiConsensusBusy: Boolean = false,
    val aiConsensusByKey: Map<String, MobileAiConsensusCard> = emptyMap(),
    val brokerFlowByKey: Map<String, MobileBrokerFlowSummary> = emptyMap(),
    val fundamentalsByKey: Map<String, List<MobileFundamentalDetail>> = emptyMap(),
    val journalTrackRecord: JournalTrackRecordCard? = null,
    val journalEntries: List<JournalEntryCard> = emptyList(),
    val manualPositions: List<ManualPositionCard> = emptyList(),
    val providers: List<ProviderStatusCard> = emptyList(),
    val watchlistKeys: List<String> = emptyList(),
    val cachedStaleByKey: Map<String, String> = emptyMap(),
    val workManagerEnabled: Boolean = false,
    val deviceRamGb: Double = 0.0,
    val liteRtReady: Boolean = false,
) {
    fun activeEquity(): LiveEquityCard? = equityByKey[selectedKey]
    fun activeCrypto(): LiveCryptoCard? = cryptoByKey[selectedKey]
    fun activeForex(): LiveForexCard? = forexByKey[selectedKey]
    fun activeQuote(): MobileQuote? = quoteByKey[selectedKey]
    fun activeDrawings(): List<MobileDrawing> = drawingsByKey[selectedKey].orEmpty()
    fun activeSignal(): MobileSignal? = signalByKey[selectedKey]
    fun activeStatus(): String? = statusByKey[selectedKey]
    fun activeError(): UiError? = errorByKey[selectedKey]
    fun activeCachedStale(): String? = cachedStaleByKey[selectedKey]
    fun activeNews(): List<MobileNewsSentiment> = newsByKey[selectedKey].orEmpty()
    fun activeModelCard(): MobileModelCard? = modelCardByKey[selectedKey]
    fun activeForecast(): MobileForecastCard? = forecastByKey[selectedKey]
    fun activeMaturedScores(): MobileMaturedScoreSummary? = maturedScoresByKey[selectedKey]
    fun activeBacktest(): MobileQuantBacktestCard? = backtestByKey[selectedKey]
    fun activeAiConsensus(): MobileAiConsensusCard? = aiConsensusByKey[selectedKey]
    fun activeBrokerFlow(): MobileBrokerFlowSummary? = brokerFlowByKey[selectedKey]
    fun activeFundamentals(): List<MobileFundamentalDetail> = fundamentalsByKey[selectedKey].orEmpty()

    fun catalogRows(): List<MobileInstrument> {
        val query = searchQuery.trim()
        val remote = assetFilter != "watchlist" && searchResults.isNotEmpty()
        val source = if (remote) searchResults else instruments
        val filtered = source.filter { instrument ->
            val inScope = when (assetFilter) {
                "watchlist" -> instrument.canonicalKey in watchlistKeys
                "equity" -> instrument.assetClass == "equity" || instrument.assetClass == "index"
                "crypto", "fx" -> instrument.assetClass == assetFilter
                else -> true
            }
            inScope && (remote || instrument.symbol.contains(query, ignoreCase = true) ||
                instrument.name.contains(query, ignoreCase = true))
        }
        return when (marketSort) {
            MobileMarketSort.DEFAULT -> filtered
            MobileMarketSort.CHANGE_DESC -> filtered.sortedWith(
                compareBy<MobileInstrument> { quoteByKey[it.canonicalKey]?.changePct24h == null }
                    .thenByDescending { quoteByKey[it.canonicalKey]?.changePct24h ?: Double.NEGATIVE_INFINITY }
            )
            MobileMarketSort.PRICE_DESC -> filtered.sortedWith(
                compareBy<MobileInstrument> { quoteByKey[it.canonicalKey]?.price == null }
                    .thenByDescending { quoteByKey[it.canonicalKey]?.price ?: Double.NEGATIVE_INFINITY }
            )
        }
    }
}

object MobileStrings {
    fun tabLabel(tab: MobileNavTab, locale: AppLocale): String = when (locale) {
        AppLocale.EN -> when (tab) {
            MobileNavTab.Markets -> "Markets"
            MobileNavTab.Chart -> "Chart"
            MobileNavTab.Research -> "Research"
            MobileNavTab.Journal -> "Journal"
            MobileNavTab.Settings -> "Settings"
        }
        AppLocale.ID -> when (tab) {
            MobileNavTab.Markets -> "Pasar"
            MobileNavTab.Chart -> "Grafik"
            MobileNavTab.Research -> "Riset"
            MobileNavTab.Journal -> "Jurnal"
            MobileNavTab.Settings -> "Pengaturan"
        }
    }

    fun analysisBadge(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "Analysis Only"
        AppLocale.ID -> "Khusus Analisis"
    }

    fun journalBanner(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "Recommendation Journal — Immutable signal log & manual notes; no order execution."
        AppLocale.ID -> "Jurnal Rekomendasi — Catatan sinyal permanen & posisi manual; tanpa eksekusi order."
    }

    fun signalBriefSubtitle(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "Grounded signal breakdown synthesized strictly from verified market records."
        AppLocale.ID -> "Ringkasan sinyal terstruktur berdasarkan data pasar terverifikasi."
    }

    fun humanizeStrategyReason(raw: String): String {
        return raw
            .replace(Regex("""ma_alignment_v\d+@[0-9.]+"""), "Moving Average Stack")
            .replace(Regex("""\s*\(active weight \d+%\)|\s*across \d+% active weight""", RegexOption.IGNORE_CASE), "")
            .replace(Regex("""EV-[A-Z0-9-]+:\s*"""), "")
            .replace("Bullish MA20/30/45 Alignment + RSI Filter", "Trend & Momentum Blend")
            .replace(Regex("""\s{2,}"""), " ")
            .trim()
    }

    fun researchHeading(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "Market Research"
        AppLocale.ID -> "Riset Pasar"
    }

    fun analyzeAction(symbol: String, busy: Boolean, locale: AppLocale): String = when (locale) {
        AppLocale.EN -> if (busy) "Analyzing $symbol..." else "Analyze $symbol"
        AppLocale.ID -> if (busy) "Menganalisis $symbol..." else "Analisis $symbol"
    }

    fun retry(locale: AppLocale): String = if (locale == AppLocale.ID) "Coba Lagi" else "Retry"
    fun details(open: Boolean, locale: AppLocale): String = when (locale) {
        AppLocale.EN -> if (open) "Hide details" else "Details"
        AppLocale.ID -> if (open) "Tutup detail" else "Detail"
    }
    fun supportingMetrics(open: Boolean, locale: AppLocale): String = when (locale) {
        AppLocale.EN -> if (open) "Hide metrics" else "Show metrics"
        AppLocale.ID -> if (open) "Sembunyikan metrik" else "Lihat metrik lain"
    }
    fun emptyResearchTitle(symbol: String, locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "No analysis for $symbol yet"
        AppLocale.ID -> "Belum ada hasil untuk $symbol"
    }
    fun emptyResearchBody(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "Tap the button above to load live prices and setup levels."
        AppLocale.ID -> "Ketuk tombol di atas untuk mengambil harga dan level setup terkini."
    }
    fun jargonGloss(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "SL: Stop-Loss exit · TP: Target Price · R: Risk-to-reward multiple"
        AppLocale.ID -> "SL: Batas rugi · TP: Target ambil untung · R: Rasio imbal hasil terhadap risiko"
    }
    fun mixedSignalsCallout(locale: AppLocale): String = when (locale) {
        AppLocale.EN -> "Mixed read: fundamental score and short-term technical setup diverge."
        AppLocale.ID -> "Sinyal terbelah: penilaian fundamental dan tren teknikal jangka pendek berbeda arah."
    }
}
