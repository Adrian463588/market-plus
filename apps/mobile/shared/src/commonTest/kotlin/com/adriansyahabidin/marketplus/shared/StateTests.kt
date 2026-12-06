package com.adriansyahabidin.marketplus.shared

import kotlin.test.Test
import kotlin.test.assertEquals

class StateTests {
    @Test
    fun defaultStateUsesCanonicalInstrumentKey() {
        val st = MobileUiState()
        assertEquals("BINANCE:BTCUSDT:crypto:USDT", st.selectedKey)
        assertEquals("1d", st.interval)
    }
}
