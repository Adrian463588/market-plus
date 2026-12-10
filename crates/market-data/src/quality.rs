//! Market data quality checks gating downstream backtests and forecasts.

use market_plus_domain::{AssetClass, Bar, Interval};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataQualityReport {
    pub instrument_key: String,
    pub interval: Interval,
    pub bar_count: usize,
    pub missing_bars: usize,
    pub max_zero_volume_streak: usize,
    pub split_jump_timestamps: Vec<i64>,
    pub stale: bool,
    pub age_ms: i64,
    pub passed: bool,
    pub warnings: Vec<String>,
}

/// Evaluates bar continuity, zero-volume streaks, large overnight/split jumps, and freshness.
pub fn evaluate_bar_quality(bars: &[Bar], interval: Interval, now_ms: i64) -> DataQualityReport {
    if bars.is_empty() {
        return DataQualityReport {
            instrument_key: String::new(),
            interval,
            bar_count: 0,
            missing_bars: 0,
            max_zero_volume_streak: 0,
            split_jump_timestamps: Vec::new(),
            stale: true,
            age_ms: i64::MAX,
            passed: false,
            warnings: vec!["No market bars available for quality validation.".into()],
        };
    }

    let key = bars[0].instrument_id.canonical_key();
    let step_ms = interval.duration_ms().max(1);
    let mut missing_bars = 0usize;
    let mut non_monotonic = false;
    let mut max_zero_streak = 0usize;
    let mut cur_zero_streak = 0usize;
    let mut split_jumps = Vec::new();

    for (idx, b) in bars.iter().enumerate() {
        let vol = b.volume.to_f64().unwrap_or(0.0);
        if vol <= 0.0 {
            cur_zero_streak += 1;
            max_zero_streak = max_zero_streak.max(cur_zero_streak);
        } else {
            cur_zero_streak = 0;
        }
        if idx > 0 {
            let prev = &bars[idx - 1];
            if b.open_ts <= prev.open_ts {
                non_monotonic = true;
            } else {
                let delta = b.open_ts - prev.open_ts;
                // Ignore normal weekend/holiday gaps on daily/weekly bars (< 5x step) unless much wider
                let threshold = if matches!(interval, Interval::D1 | Interval::W1 | Interval::Mo1) {
                    step_ms.saturating_mul(6)
                } else {
                    step_ms.saturating_mul(2)
                };
                if delta > threshold {
                    let est_missed = ((delta / step_ms) - 1).max(1) as usize;
                    missing_bars = missing_bars.saturating_add(est_missed);
                }
            }
            let prev_c = prev.close.to_f64().unwrap_or(0.0);
            let cur_c = b.close.to_f64().unwrap_or(0.0);
            if prev_c > 0.0 && ((cur_c - prev_c).abs() / prev_c) > 0.45 {
                split_jumps.push(b.open_ts);
            }
        }
    }

    let latest_close = bars.last().map(|b| b.close_ts).unwrap_or(0);
    let age_ms = (now_ms - latest_close).max(0);
    let max_fresh_age = match interval {
        Interval::M1 => 5 * 60_000,
        Interval::M5 => 20 * 60_000,
        Interval::M15 => 45 * 60_000,
        Interval::M30 => 90 * 60_000,
        Interval::H1 => 3 * 3_600_000,
        Interval::H4 => 12 * 3_600_000,
        Interval::D1 | Interval::W1 | Interval::Mo1 => 7 * 86_400_000,
    };
    let stale = age_ms > max_fresh_age;

    let mut warnings = Vec::new();
    if non_monotonic {
        warnings.push("Non-monotonic bar timestamps detected.".into());
    }
    if missing_bars > 0 {
        warnings.push(format!("Detected ~{missing_bars} missing interval bars."));
    }
    if bars[0].instrument_id.asset_class != AssetClass::Fx && max_zero_streak >= 3 {
        warnings.push(format!(
            "Consecutive zero-volume streak of {max_zero_streak} bars."
        ));
    }
    if !split_jumps.is_empty() {
        warnings.push(format!(
            "Large (>45%) unadjusted/split jump detected on {} bar(s).",
            split_jumps.len()
        ));
    }
    if stale {
        warnings.push(format!(
            "Latest bar is stale (age {} min).",
            age_ms / 60_000
        ));
    }

    let passed = bars.len() >= 2 && !non_monotonic && !stale && (missing_bars * 4 <= bars.len());
    DataQualityReport {
        instrument_key: key,
        interval,
        bar_count: bars.len(),
        missing_bars,
        max_zero_volume_streak: max_zero_streak,
        split_jump_timestamps: split_jumps,
        stale,
        age_ms,
        passed,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{InstrumentId, VolumeKind};
    use rust_decimal::Decimal;

    fn mk_bar(open_ts: i64, close: i64, vol: i64) -> Bar {
        let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let px = Decimal::from(close);
        Bar {
            instrument_id: id,
            interval: Interval::D1,
            open_ts,
            close_ts: open_ts + 86_400_000 - 1,
            open: px,
            high: px,
            low: px,
            close: px,
            volume: Decimal::from(vol),
            volume_kind: VolumeKind::ExchangeVolume,
            provider_id: "yahoo_public".into(),
            revision: 1,
            is_final: true,
            received_ts: open_ts + 86_400_000,
        }
    }

    #[test]
    fn flags_split_jump_zero_volume_and_staleness() {
        let t0 = 1_700_000_000_000i64;
        let bars = vec![
            mk_bar(t0, 10_000, 100),
            mk_bar(t0 + 86_400_000, 10_000, 0),
            mk_bar(t0 + 2 * 86_400_000, 10_000, 0),
            mk_bar(t0 + 3 * 86_400_000, 4_000, 0), // 60% drop + 3 zero-vol bars
        ];
        let rep = evaluate_bar_quality(&bars, Interval::D1, t0 + 30 * 86_400_000);
        assert!(rep.stale);
        assert!(!rep.passed);
        assert_eq!(rep.max_zero_volume_streak, 3);
        assert_eq!(rep.split_jump_timestamps.len(), 1);
    }
}
