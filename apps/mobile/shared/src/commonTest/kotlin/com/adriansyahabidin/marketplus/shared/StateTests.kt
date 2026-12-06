package com.adriansyahabidin.marketplus.shared

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class StateTests {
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
        assertTrue(MobileStrings.analyzeAction("BBCA", false, AppLocale.ID).contains("BBCA"))
    }
}
