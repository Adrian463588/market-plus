package com.adriansyahabidin.marketplus.shared

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class StateTests {
    @Test
    fun catalogUsesCurrentRemoteRowsAndKeepsWatchlistLocal() {
        val bbca = MobileInstrument("IDX:BBCA:equity:IDR", "IDX", "BBCA", "equity", "IDR", "Bank Central Asia", "Asia/Jakarta")
        val inco = MobileInstrument("IDX:INCO:equity:IDR", "IDX", "INCO", "equity", "IDR", "Vale Indonesia", "Asia/Jakarta")
        val state = MobileUiState(instruments = listOf(bbca), searchResults = listOf(inco),
            assetFilter = "equity", watchlistKeys = listOf(bbca.canonicalKey))
        assertEquals(listOf(inco), state.catalogRows())
        assertEquals(listOf(bbca), state.copy(assetFilter = "watchlist").catalogRows())
        assertEquals(emptyList(), state.copy(searchResults = emptyList(), searchQuery = "inco").catalogRows())
    }

    @Test
    fun defaultStateUsesCanonicalInstrumentKey() {
        val st = MobileUiState()
        assertEquals("BINANCE:BTCUSDT:crypto:USDT", st.selectedKey)
        assertEquals("1d", st.interval)
    }

    @Test
    fun symbolKeyedStateNeverLeaksResultAcrossSymbols() {
        val bbcaKey = "IDX:BBCA:equity:IDR"
        val ltcKey = "BINANCE:LTCUSDT:crypto:USDT"
        val bbcaCard = LiveEquityCard(
            symbol = "BBCA",
            asOfDate = "2026-12-04",
            barsCount = 476,
            latestClose = 6100.0,
            latestVolume = 147_757_300.0,
            rating = "Buy",
            ratingScore = 70.0,
            peRatio = 13.04,
            pbRatio = 2.67,
            roePct = 20.4,
            netMarginPct = 50.3,
            signal = "Buy",
            confidence = 0.36,
            entryLow = 5950.0,
            entryHigh = 6100.0,
            stopLoss = 5450.0,
            target1 = 6425.0,
            target2 = 6775.0,
            rr1 = 0.70,
            rr2 = 1.30,
            indicatorsSummary = "SMA20 5721",
        )
        val bbcaSig = MobileSignal(bbcaKey, "buy", 36, "equity-live", "5,450 IDR", "2026-12-04", "BBCA closed at 6,100 IDR")
        val state = MobileUiState(
            selectedKey = ltcKey,
            equityByKey = mapOf(bbcaKey to bbcaCard),
            signalByKey = mapOf(bbcaKey to bbcaSig),
            statusByKey = mapOf(bbcaKey to "Updated 2026-12-04 · Yahoo Finance"),
        )
        assertNull(state.activeEquity())
        assertNull(state.activeSignal())
        assertNull(state.activeStatus())

        val onBbca = state.copy(selectedKey = bbcaKey)
        assertEquals("BBCA", onBbca.activeEquity()?.symbol)
        assertEquals("buy", onBbca.activeSignal()?.direction)
    }

    @Test
    fun errorMapperHidesRawUrlsAndMapsStates() {
        val offline = UiErrorMapper.fromThrowable(
            RuntimeException("msg=Binance network error: error sending request for url (https://data-api.binance.vision/api/v3/klines?symbol=LTCUSDT)"),
            AppLocale.EN
        )
        assertEquals(UiErrorKind.Offline, offline.kind)
        assertFalse(offline.title.contains("https://"))
        assertFalse(offline.message.contains("msg="))
        assertTrue(offline.technicalDetails?.contains("data-api.binance.vision") == true)

        val rate = UiErrorMapper.fromThrowable(RuntimeException("HTTP 429 rate limit"), AppLocale.ID)
        assertEquals(UiErrorKind.RateLimited, rate.kind)
        assertTrue(rate.message.contains("Tunggu"))

        val srv = UiErrorMapper.fromThrowable(RuntimeException("HTTP 503 Service Unavailable"), AppLocale.EN)
        assertEquals(UiErrorKind.Server, srv.kind)
    }

    @Test
    fun bilingualStringsProvideBothEnglishAndIndonesian() {
        assertEquals("Retry", MobileStrings.retry(AppLocale.EN))
        assertEquals("Coba Lagi", MobileStrings.retry(AppLocale.ID))
        assertEquals("Journal", MobileStrings.tabLabel(MobileNavTab.Journal, AppLocale.EN))
        assertEquals("Jurnal", MobileStrings.tabLabel(MobileNavTab.Journal, AppLocale.ID))
        assertTrue(MobileStrings.analyzeAction("BBCA", false, AppLocale.ID).contains("BBCA"))
        assertTrue(MobileStrings.signalBriefSubtitle(AppLocale.EN).contains("verified market"))
        val cleaned = MobileStrings.humanizeStrategyReason("EV-TECH-12: Bullish MA20/30/45 Alignment + RSI Filter (active weight 40%)")
        assertFalse(cleaned.contains("active weight"))
        assertFalse(cleaned.contains("EV-TECH"))
    }

    @Test
    fun sentimentCalculatorCountsDistributionAndDrivers() {
        val sample = listOf(
            MobileNewsSentiment("1", "BBCA credit growth stays resilient", "Yahoo RSS", "https://example.com/1", 1000L, 0.55, 0.2, listOf("credit growth")),
            MobileNewsSentiment("2", "Central bank holds policy rate", "IDX News", "https://example.com/2", 2000L, 0.0, 0.3, listOf("policy hold")),
            MobileNewsSentiment("3", "Margin compression flagged", "IDX News", "https://example.com/3", 3000L, -0.35, 0.25, listOf("nim pressure")),
        )
        val summary = MobileSentimentCalculator.summarize(sample)
        assertEquals(3, summary.total)
        assertEquals(1, summary.bullishCount)
        assertEquals(1, summary.neutralCount)
        assertEquals(1, summary.bearishCount)
        assertEquals(listOf("credit growth", "policy hold", "nim pressure"), summary.drivers)
    }

    @Test
    fun journalAndNullableMicrostructureFieldsTrackHonesty() {
        val crypto = LiveCryptoCard(
            symbol = "LTCUSDT",
            spotPrice = 82.5,
            markPrice = null,
            spotProvider = "gate_spot",
            spotVenue = "Gate.io Spot",
            cvdNet = null,
            cvdBias = "Unavailable (no executed trades)",
            tradeCount = 0,
            spreadBps = 1.8,
            obImbalancePct = 12.0,
            valPrice = 81.0,
            pocPrice = 82.0,
            vahPrice = 83.0,
            openInterest = null,
            oiDeltaPct = null,
            fundingPct = null,
            wyckoffPhase = "Ranging",
            accRange = "81.0 - 82.0",
            distRange = "82.5 - 83.0",
            direction = "Hold",
            entryRange = "81.5 - 82.0",
            stopLoss = 80.0,
            tp1 = 84.0,
            tp2 = 85.0,
            rrSummary = "1.5R / 2.0R",
            disclaimer = "Analysis only",
        )
        val fx = LiveForexCard(
            pair = "USDJPY",
            asOf = "2026-12-06",
            barsCount = 120,
            lastClose = 151.25,
            direction = "Long",
            confidence = 0.65,
            entryPrice = 151.25,
            stopLoss = 151.05,
            stopPips = 20.0,
            tp1 = 151.55,
            tp1Pips = 30.0,
            tp2 = 151.85,
            tp2Pips = 60.0,
            observedSpreadPips = null,
            indicatorsSummary = "EMA9 151.20",
            replaySummary = "12 trades",
        )
        val st = MobileUiState(
            tab = MobileNavTab.Journal,
            cryptoByKey = mapOf("BINANCE:LTCUSDT:crypto:USDT" to crypto),
            forexByKey = mapOf("FX_REF:USDJPY:fx:JPY" to fx),
            journalTrackRecord = JournalTrackRecordCard(totalLogged = 4, evaluatedCount = 3, wins = 2, losses = 1, hitRatePct = 66.7, expectancyR = 0.5),
        )
        assertNull(crypto.cvdNet)
        assertNull(fx.observedSpreadPips)
        assertEquals(MobileNavTab.Journal, st.tab)
        assertEquals(66.7, st.journalTrackRecord?.hitRatePct)
    }

    @Test
    fun quotesAndAllTenDrawingToolsStayIsolatedPerSymbol() {
        val solKey = "BINANCE:SOLUSDT:crypto:USDT"
        val bmriKey = "IDX:BMRI:equity:IDR"
        val solQuote = MobileQuote(solKey, 148.5, 4.2, "binance", "LIVE", 1_796_550_000_000L)
        val solDrawing = MobileDrawing(
            id = "dr-sol-1",
            instrumentKey = solKey,
            interval = "30m",
            drawingType = MobileDrawingTool.CHANNEL.wireName,
            anchors = listOf(
                MobileDrawingAnchor(1_796_500_000_000L, 140.0),
                MobileDrawingAnchor(1_796_520_000_000L, 146.0),
                MobileDrawingAnchor(1_796_520_000_000L, 143.0),
            )
        )
        val st = MobileUiState(
            selectedKey = bmriKey,
            interval = "30m",
            rangeCode = "3M",
            quoteByKey = mapOf(solKey to solQuote),
            drawingsByKey = mapOf(solKey to listOf(solDrawing)),
        )
        assertEquals("30m", st.interval)
        assertEquals("3M", st.rangeCode)
        assertNull(st.activeQuote())
        assertTrue(st.activeDrawings().isEmpty())

        val onSol = st.copy(selectedKey = solKey)
        assertEquals(148.5, onSol.activeQuote()?.price)
        assertEquals(1, onSol.activeDrawings().size)
        assertEquals(11, MobileDrawingTool.entries.size)
    }

    @Test
    fun analysisConsistencyWarningsAndMa2045DefaultsTrackPerSymbol() {
        val bbcaKey = "IDX:BBCA:equity:IDR"
        val warnCard = LiveEquityCard(
            symbol = "BBCA",
            asOfDate = "2026-12-06",
            barsCount = 210,
            latestClose = 6100.0,
            latestVolume = 100_000.0,
            rating = "Hold",
            ratingScore = 52.0,
            peRatio = 13.0,
            pbRatio = 2.6,
            roePct = 20.0,
            netMarginPct = 50.0,
            signal = "Hold",
            confidence = 0.45,
            entryLow = 5950.0,
            entryHigh = 6100.0,
            stopLoss = 5700.0,
            target1 = 6200.0,
            target2 = 6400.0,
            rr1 = 0.7,
            rr2 = 1.2,
            indicatorsSummary = "SMA20 5980 · SMA30 5950 · SMA45 5910",
            isWatchOnly = true,
            warnings = listOf("TP1 below 1.00R — downgraded to Hold / Watch levels."),
        )
        val st = MobileUiState(
            selectedKey = bbcaKey,
            ma20 = listOf(5980.0),
            ma30 = listOf(5950.0),
            ma45 = listOf(5910.0),
            showPlanOnChart = true,
            equityByKey = mapOf(bbcaKey to warnCard),
        )
        assertTrue(st.showPlanOnChart)
        assertEquals(5980.0, st.ma20.first())
        assertEquals(5910.0, st.ma45.first())
        assertTrue(st.activeEquity()?.isWatchOnly == true)
        assertEquals(1, st.activeEquity()?.warnings?.size)
    }

    @Test
    fun newsSentimentAndModelCardsStayIsolatedPerSymbol() {
        val btcKey = "BINANCE:BTCUSDT:crypto:USDT"
        val bbcaKey = "IDX:BBCA:equity:IDR"
        val btcNews = listOf(
            MobileNewsSentiment(
                id = "news-1",
                title = "Bitcoin ETF inflow strengthens",
                sourceName = "CoinTelegraph RSS",
                sourceUrl = "https://cointelegraph.com/example",
                publishedTs = 1796515200000L,
                score = 0.75,
                uncertainty = 0.33,
                evidenceSpans = listOf("inflow"),
            )
        )
        val btcMl = MobileModelCard(
            modelName = "L2-Logistic-Directional",
            version = "1.0.0",
            trainSamples = 334,
            testSamples = 139,
            embargoBars = 5,
            modelBrier = 0.253,
            baselineBrier = 0.250,
            modelLogLoss = 0.699,
            baselineLogLoss = 0.694,
            modelBalancedAccuracy = 0.471,
            baselineBalancedAccuracy = 0.500,
            psiDrift = 0.04,
        )
        val st = MobileUiState(
            selectedKey = bbcaKey,
            newsByKey = mapOf(btcKey to btcNews),
            modelCardByKey = mapOf(btcKey to btcMl),
        )
        assertTrue(st.activeNews().isEmpty())
        assertNull(st.activeModelCard())

        val onBtc = st.copy(selectedKey = btcKey)
        assertEquals(1, onBtc.activeNews().size)
        assertEquals("CoinTelegraph RSS", onBtc.activeNews().first().sourceName)
        assertEquals(334, onBtc.activeModelCard()?.trainSamples)
    }

    @Test
    fun catalogSortRanksQuotedInstrumentsAndKeepsMissingQuotesLast() {
        val bbca = MobileInstrument("IDX:BBCA:equity:IDR", "IDX", "BBCA", "equity", "IDR", "Bank Central Asia", "Asia/Jakarta")
        val btc = MobileInstrument("BINANCE:BTCUSDT:crypto:USDT", "BINANCE", "BTCUSDT", "crypto", "USDT", "Bitcoin", "UTC")
        val sol = MobileInstrument("BINANCE:SOLUSDT:crypto:USDT", "BINANCE", "SOLUSDT", "crypto", "USDT", "Solana", "UTC")
        val unquoted = MobileInstrument("IDX:TLKM:equity:IDR", "IDX", "TLKM", "equity", "IDR", "Telkom", "Asia/Jakarta")
        val quotes = mapOf(
            bbca.canonicalKey to MobileQuote(bbca.canonicalKey, price = 8700.0, changePct24h = 0.5),
            btc.canonicalKey to MobileQuote(btc.canonicalKey, price = 95000.0, changePct24h = 1.2),
            sol.canonicalKey to MobileQuote(sol.canonicalKey, price = 180.0, changePct24h = 5.4),
        )
        val base = MobileUiState(
            instruments = listOf(bbca, unquoted, btc, sol),
            quoteByKey = quotes,
        )
        assertEquals(listOf("BBCA", "TLKM", "BTCUSDT", "SOLUSDT"), base.catalogRows().map { it.symbol })

        val byMove = base.copy(marketSort = MobileMarketSort.CHANGE_DESC).catalogRows()
        assertEquals(listOf("SOLUSDT", "BTCUSDT", "BBCA", "TLKM"), byMove.map { it.symbol })

        val byPrice = base.copy(marketSort = MobileMarketSort.PRICE_DESC).catalogRows()
        assertEquals(listOf("BTCUSDT", "BBCA", "SOLUSDT", "TLKM"), byPrice.map { it.symbol })
    }

    @Test
    fun drawingVisibilityTogglePreservesLockedAndAnchors() {
        val anchors = listOf(MobileDrawingAnchor(1_700_000_000_000L, 100.0), MobileDrawingAnchor(1_700_086_400_000L, 110.0))
        val d = MobileDrawing("dr-1", "BINANCE:BTCUSDT:crypto:USDT", "1d", "trendline", anchors, locked = true, hidden = false, revision = 1)
        val hidden = d.copy(hidden = true, revision = d.revision + 1)
        assertTrue(hidden.hidden)
        assertTrue(hidden.locked)
        assertEquals(anchors, hidden.anchors)
        assertEquals(2, hidden.revision)
    }

    @Test
    fun mobileCommandParserAndSprint2SymbolScopedState() {
        val fc = MobileCommandParser.parse("BBCA.JK FC 20")
        assertEquals("BBCA", fc?.symbolQuery)
        assertEquals("FC", fc?.mnemonic)
        assertEquals("20", fc?.arg)

        val bt = MobileCommandParser.parse("bt rsi-mean-reversion")
        assertNull(bt?.symbolQuery)
        assertEquals("BT", bt?.mnemonic)
        assertEquals("rsi-mean-reversion", bt?.arg)

        val plain = MobileCommandParser.parse("SOL/USDT")
        assertEquals("SOLUSDT", plain?.symbolQuery)
        assertEquals("GP", plain?.mnemonic)

        val btcKey = "BINANCE:BTCUSDT:crypto:USDT"
        val bbcaKey = "IDX:BBCA:equity:IDR"
        val btCard = MobileQuantBacktestCard(
            strategyId = "sma-cross",
            totalReturnPct = 14.2,
            sharpeRatio = 1.45,
            maxDrawdownPct = 6.1,
            winRatePct = 55.0,
            tradeCount = 12,
            feesPaid = 125000.0,
            slippagePaid = 45000.0,
            configHash = "abc123",
            engineVersion = "2.8.0",
            disclaimer = "Research test only",
        )
        val aiCard = MobileAiConsensusCard(
            verdict = "3 roles cited",
            mode = "Offline fallback",
            modelName = "deterministic",
            summary = "Rules remain authoritative.",
            roles = listOf(MobileAiRoleBrief("Technical", "Bullish MA", listOf("EV-1"))),
            disclaimer = "Research only",
        )
        val st = MobileUiState(
            selectedKey = bbcaKey,
            backtestByKey = mapOf(btcKey to btCard),
            aiConsensusByKey = mapOf(btcKey to aiCard),
            maturedScoresByKey = mapOf(btcKey to MobileMaturedScoreSummary(3, 2, 0.012)),
        )
        assertNull(st.activeBacktest())
        assertNull(st.activeAiConsensus())
        assertNull(st.activeMaturedScores())

        val onBtc = st.copy(selectedKey = btcKey)
        assertEquals("sma-cross", onBtc.activeBacktest()?.strategyId)
        assertEquals("Offline fallback", onBtc.activeAiConsensus()?.mode)
        assertEquals(2, onBtc.activeMaturedScores()?.inBandCount)
    }

    @Test
    fun sentimentCalculatorAndHumanizerBehaveDeterministically() {
        val news = listOf(
            MobileNewsSentiment("1", "Earnings beat estimates", "Kontan", "https://kontan.co.id/1", 1000L, 0.45, 0.1, listOf("Net profit +14%")),
            MobileNewsSentiment("2", "Margin guidance steady", "Bisnis", "https://bisnis.com/2", 2000L, 0.02, 0.2, listOf("NIM 5.6%")),
            MobileNewsSentiment("3", "Sector rotation pressure", "Bloomberg", "https://bloomberg.com/3", 3000L, -0.35, 0.15, listOf("Foreign outflow")),
        )
        val summary = MobileSentimentCalculator.summarize(news)
        assertEquals(3, summary.total)
        assertEquals(1, summary.bullishCount)
        assertEquals(1, summary.neutralCount)
        assertEquals(1, summary.bearishCount)
        assertEquals(3, summary.drivers.size)

        val cleaned = MobileStrings.humanizeStrategyReason("EV-TECH-12: ma_alignment_v1@2.0.0 Bullish MA20/30/45 Alignment + RSI Filter (active weight 40%)")
        assertTrue(!cleaned.contains("EV-TECH-12"))
        assertTrue(!cleaned.contains("ma_alignment_v1@2.0.0"))
        assertTrue(cleaned.contains("Trend & Momentum Blend"))

        val briefCmd = MobileCommandParser.parse("BBCA brief")
        assertEquals("BBCA", briefCmd?.symbolQuery)
        assertEquals("BRIEF", briefCmd?.mnemonic)
    }
}
