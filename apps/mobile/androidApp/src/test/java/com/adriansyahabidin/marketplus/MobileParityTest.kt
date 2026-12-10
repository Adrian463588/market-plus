package com.adriansyahabidin.marketplus

import com.adriansyahabidin.marketplus.shared.AppLocale
import com.adriansyahabidin.marketplus.shared.MobileNavTab
import com.adriansyahabidin.marketplus.shared.MobileStrings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MobileParityTest {
    @Test
    fun bilingualLabelsAndJournalBannerPresent() {
        assertEquals("Markets", MobileStrings.tabLabel(MobileNavTab.Markets, AppLocale.EN))
        assertEquals("Pasar", MobileStrings.tabLabel(MobileNavTab.Markets, AppLocale.ID))
        assertEquals("Journal", MobileStrings.tabLabel(MobileNavTab.Journal, AppLocale.EN))
        assertEquals("Jurnal", MobileStrings.tabLabel(MobileNavTab.Journal, AppLocale.ID))
        assertTrue(MobileStrings.journalBanner(AppLocale.EN).contains("no order execution"))
        assertTrue(MobileStrings.journalBanner(AppLocale.ID).contains("tanpa eksekusi order"))
        assertTrue(MobileStrings.signalBriefSubtitle(AppLocale.EN).contains("verified market"))
    }
}
