package com.adriansyahabidin.marketplus

import com.adriansyahabidin.marketplus.shared.AppLocale
import com.adriansyahabidin.marketplus.shared.MobileNavTab
import com.adriansyahabidin.marketplus.shared.MobileStrings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MobileParityTest {
    @Test
    fun bilingualLabelsAndSimulatedBannerPresent() {
        assertEquals("Markets", MobileStrings.tabLabel(MobileNavTab.Markets, AppLocale.EN))
        assertEquals("Pasar", MobileStrings.tabLabel(MobileNavTab.Markets, AppLocale.ID))
        assertTrue(MobileStrings.simulatedBanner(AppLocale.EN).contains("no real money"))
        assertTrue(MobileStrings.simulatedBanner(AppLocale.ID).contains("tanpa uang riil"))
    }
}
