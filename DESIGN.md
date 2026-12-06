# Market Plus — Design System & Interaction Specification

**Canonical Sources:**
- Desktop CSS tokens: `apps/desktop/ui/src/styles/tokens.css`
- Android Material 3 & tokens: `apps/mobile/androidApp/src/main/java/com/adriansyahabidin/marketplus/ui/Theme.kt`
- Copy & locales: `apps/desktop/ui/src/i18n.ts` and `MobileStrings` in `apps/mobile/shared/src/commonMain/kotlin/com/adriansyahabidin/marketplus/shared/MarketPlusState.kt`

## 1. Color Roles & Measured WCAG 2.2 AA Contrast
No hardcoded hex colors in UI screens; reference tokens only.

| Role | Light Value | Dark Value | Measured Contrast (FG / Surface or Bg) |
|---|---|---|---|
| Background (`--mp-bg`) | `#F7F8FC` | `#111827` | Base canvas (`14.64:1` / `15.08:1` w/ primary text) |
| Surface (`--mp-surface`) | `#FFFFFF` | `#1B2535` | Primary card & navigation container |
| Surface Alt (`--mp-surface-alt`) | `#F1F4FA` | `#222E42` | Tonal metric tiles & inputs |
| Text Primary (`--mp-text-primary`) | `#17243B` | `#E7EDF7` | **15.53:1** (Light) / **13.10:1** (Dark) — AAA |
| Text Secondary (`--mp-text-secondary`) | `#53647A` | `#9AA8BE` | **6.05:1** (Light) / **6.40:1** (Dark) — AA |
| Text Tertiary (`--mp-text-tertiary`) | `#5E6F85` | `#8A99B0` | **5.07:1** (Light) / **5.92:1** (Dark) — AA |
| Accent (`--mp-accent` / `primary`) | `#3455A4` | `#6E95F5` | **7.04:1** (Light) / **5.34:1** (Dark) |
| On-Accent (`--mp-on-accent`) | `#FFFFFF` | `#0B1220` | **7.04:1** (Light) / **6.49:1** (Dark) |
| Positive (`--mp-up`) | `#16734D` | `#34C38F` | **5.84:1** (Light) / **6.86:1** (Dark) |
| Negative (`--mp-down`) | `#B13A48` | `#F06A78` | **5.89:1** (Light) / **5.16:1** (Dark) |
| Warning (`--mp-warning`) | `#9A6200` | `#F2B84B` | **5.10:1** (Light) / **8.61:1** (Dark) |
| Analysis-Only Badge (`--mp-sim-text`/`bg` token alias) | `#3B2D70` / `#EEE8FA` | `#DDD4FA` / `#292242` | **9.78:1** (Light) / **10.61:1** (Dark) — AAA |
| Control Border (`--mp-border-strong`) | `#8595AB` | `#60728E` | **3.05:1** (Light) / **3.27:1** (Dark) — AA UI Components |
| Decorative Divider (`--mp-border`) | `#DCE3EF` | `#2E3C54` | Tonal separator inside cards (`HorizontalDivider` / `.mp-divider`) |

## 2. Typography, Spacing, Radii & Motion
- **Type Scale (6 steps):** `--mp-text-xs` (`12px`), `--mp-text-sm` (`13px`), `--mp-text-base` (`14px`), `--mp-text-lg` (`16px`), `--mp-text-xl` (`20px`), `--mp-text-2xl` (`24px`). Android mirrors Material 3 typography respecting `1.0x`–`2.0x` system font scaling.
- **Numerals:** All prices, percentages, P/E ratios, stop-loss, targets, and timestamps enforce tabular lining numerals (`font-variant-numeric: tabular-nums` on Web/Desktop, `fontFeatureSettings = "tnum"` on Android).
- **Spacing Scale:** `4px/dp` (`--mp-space-1`), `8px/dp` (`space-2`), `12px/dp` (`space-3`), `16px/dp` (`space-4`), `24px/dp` (`space-6`), `32px/dp` (`space-8`).
- **Corner Radii (Max 2):** Small interactive controls & tiles `8px/dp` (`--mp-radius-sm`), elevated cards/containers `12px/dp` (`--mp-radius-md`).
- **Motion:** Subtle state feedback only (`150ms` fast, `200ms` base); honors `@media (prefers-reduced-motion: reduce)` (`0.01ms` instant settle).

## 3. Core Components & Layout Hierarchy
- **Information Order (Research):** Verdict header (symbol, formatted price, directional `▲/▼/◆` badge, data freshness + source) → Labeled lenses (`Fundamental` vs `Technical` + `Mixed read` callout when divergent) → 1-line summary → 4-number Trade Plan (`Entry`, `SL`, `TP1`, `TP2` in equal-height `IntrinsicSize.Min` rows + tap-to-toggle jargon gloss) → Collapsible supporting metrics (`Show metrics`).
- **Button Hierarchy:** Strictly one filled primary CTA per view (`Refresh Prices`, `Run Historical Test`, `Analyze <SYM>`, `Evaluate Journal`). Secondary actions use `.mp-btn` / `OutlinedButton`; utility chrome uses quiet `.mp-btn-ghost` / `TextButton`.
- **Required States:** Initial, Loading Skeleton (`.mp-skeleton` / `ResearchLoadingSkeleton`), Empty with plain next step, Cached-Stale (`Cached (as of <ts>) — Stale until refreshed`), Partial, Typed Error Banner (`UiErrorBanner` / `.mp-error-banner` with plain summary, `Retry`, and collapsible `Details` hiding raw URLs/`msg=`), Offline, Success.
- **Symbol Isolation:** Android Research state (`equityByKey`, `cryptoByKey`, `forexByKey`, `signalByKey`, `statusByKey`, `errorByKey`) and Desktop `Signal Inspector` key strictly on canonical `instrumentKey` so results, freshness tags, and errors never render under a different symbol.
- **Non-Color-Only Direction:** Always pair green/red tints with directional symbols (`▲`, `▼`, `◆`), explicit text (`Buy`, `Sell`, `Long`, `Short`), or hollow/filled candlesticks.

## 4. Voice, Copy Guide & EN/ID Glossary
- **Tone:** Sentence case, active voice, concrete numbers, concise lengths (buttons <= 3 words, banners <= 2 short sentences, helpers <= 1 sentence). Ban filler/hype (`seamless`, `unleash`, `leverage`, exclamation marks, decorative emoji).
- **Analysis-Only Clarity:** One global `Analysis Only` / `Khusus Analisis` badge in the top header; Recommendation Journal (`Journal` / `Jurnal`) banner explicitly notes immutable recommendation logging and manual notes with zero order execution.

| Concept | English (`EN`) | Indonesian (`ID`) |
|---|---|---|
| Analysis Mode | Analysis Only | Khusus Analisis |
| Recommendation Log | Journal / Historical Test | Jurnal / Uji Historis |
| Fetch / Analyze | Analyze `<SYMBOL>` / Refresh Prices | Analisis `<SYMBOL>` / Segarkan Harga |
| Unavailable Model | AI Model Unavailable | Model AI Tidak Tersedia |
| Retry Action | Retry | Coba Lagi |
| Expand Technical Details | Technical details / Show metrics | Detail teknis / Lihat metrik lain |
| Stop-Loss / Target | Stop-Loss (SL) / Target Price (TP) | Batas rugi (SL) / Target ambil untung (TP) |
| Divergent Signals | Mixed read | Sinyal terbelah |
| Research Tab | Research | Riset |
| Signal Inspector | Signal Inspector | Inspektur Sinyal |

## 5. Visual Unslop Checklist
- No gradient/glassmorphism overlays, no shadow + border stacking, no repeated icon-in-circle rows, no redundant badges, no inline dot-separated text walls where label/value tiles belong, and `48dp` minimum touch targets on Android (`32px+` on Desktop).
