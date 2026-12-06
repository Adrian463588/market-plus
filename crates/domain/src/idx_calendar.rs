//! Official IDX (BEI) WIB (UTC+7) trading calendar, sessions, 2026 holidays,
//! Fraksi Harga tick-size schedule, and 100-share lot rules.

use serde::{Deserialize, Serialize};

pub const IDX_LOT_SIZE: u32 = 100;
const WIB_OFFSET_MS: i64 = 7 * 3_600_000;

/// Official Indonesia national & BEI 2026 public holidays (YYYY-MM-DD, WIB).
pub const IDX_HOLIDAYS_2026: &[(&str, &str)] = &[
    ("2026-01-01", "New Year's Day"),
    ("2026-01-16", "Isra Mi'raj"),
    ("2026-02-17", "Chinese New Year"),
    ("2026-03-19", "Nyepi Day"),
    ("2026-03-20", "Eid al-Fitr (Est. / SKB)"),
    ("2026-03-23", "Eid al-Fitr Joint Holiday"),
    ("2026-03-24", "Eid al-Fitr Joint Holiday"),
    ("2026-04-03", "Good Friday"),
    ("2026-05-01", "International Labor Day"),
    ("2026-05-14", "Ascension of Jesus Christ"),
    ("2026-05-27", "Eid al-Adha"),
    ("2026-06-01", "Pancasila Day"),
    ("2026-06-16", "Islamic New Year"),
    ("2026-08-17", "Independence Day"),
    ("2026-08-25", "Prophet Muhammad's Birthday"),
    ("2026-12-25", "Christmas Day"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdxMarketStatus {
    pub wib_date: String,
    pub wib_time: String,
    pub timezone: String,
    pub is_trading_day: bool,
    pub session_state: String,
    pub holiday_name: Option<String>,
}

/// Converts UNIX epoch days since 1970-01-01 to `(year, month, day)`.
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y as i32, m as u32, d as u32)
}

pub fn wib_components(utc_ms: i64) -> (i32, u32, u32, u8, u32, u32, u32) {
    let wib_ms = utc_ms + WIB_OFFSET_MS;
    let total_secs = wib_ms.div_euclid(1000);
    let days = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400) as u32;
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    // 1970-01-01 was Thursday (3 if Mon=0..Sun=6)
    let weekday = (days + 3).rem_euclid(7) as u8; // 0=Mon .. 4=Fri, 5=Sat, 6=Sun
    let (y, m, d) = civil_from_days(days);
    (y, m, d, weekday, hour, minute, second)
}

pub fn format_wib_date(utc_ms: i64) -> String {
    let (y, m, d, _, _, _, _) = wib_components(utc_ms);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn holiday_name_for_wib_date(date_str: &str) -> Option<&'static str> {
    IDX_HOLIDAYS_2026
        .iter()
        .find(|(d, _)| *d == date_str)
        .map(|(_, name)| *name)
}

pub fn idx_session_status(utc_ms: i64) -> IdxMarketStatus {
    let (y, m, d, weekday, hour, minute, _) = wib_components(utc_ms);
    let wib_date = format!("{y:04}-{m:02}-{d:02}");
    let wib_time = format!("{hour:02}:{minute:02} WIB");
    let holiday = holiday_name_for_wib_date(&wib_date).map(str::to_string);
    let hm = hour * 100 + minute;

    let (is_trading_day, session_state) = if weekday >= 5 {
        (false, "Weekend Closed".to_string())
    } else if let Some(ref h) = holiday {
        (false, format!("Holiday ({h})"))
    } else if weekday == 4 {
        // Friday IDX schedule
        if (900..=1130).contains(&hm) {
            (true, "Session I Open (Fri)".into())
        } else if (1131..1400).contains(&hm) {
            (true, "Friday Lunch Break".into())
        } else if (1400..=1549).contains(&hm) {
            (true, "Session II Open (Fri)".into())
        } else if (1550..=1615).contains(&hm) {
            (true, "Pre-Closing / Post-Close".into())
        } else {
            (true, "After Hours Closed".into())
        }
    } else {
        // Monday - Thursday IDX schedule
        if (900..=1200).contains(&hm) {
            (true, "Session I Open".into())
        } else if (1201..1330).contains(&hm) {
            (true, "Lunch Break".into())
        } else if (1330..=1549).contains(&hm) {
            (true, "Session II Open".into())
        } else if (1550..=1615).contains(&hm) {
            (true, "Pre-Closing / Post-Close".into())
        } else {
            (true, "After Hours Closed".into())
        }
    };

    IdxMarketStatus {
        wib_date,
        wib_time,
        timezone: "Asia/Jakarta (WIB)".into(),
        is_trading_day,
        session_state,
        holiday_name: holiday,
    }
}

/// IDX Fraksi Harga tick schedule (BEI equity price tiers).
pub fn idx_tick_size(price: f64) -> f64 {
    if price < 200.0 {
        1.0
    } else if price < 500.0 {
        2.0
    } else if price < 2_000.0 {
        5.0
    } else if price < 5_000.0 {
        10.0
    } else {
        25.0
    }
}

pub fn align_idx_tick(price: f64) -> f64 {
    let tick = idx_tick_size(price);
    ((price / tick).round() * tick).max(tick)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idx_wib_sessions_and_holidays() {
        // 2026-08-17 03:00Z = 10:00 WIB Monday (Independence Day)
        let aug17_1000_wib = 1_786_935_600_000;
        let hol = idx_session_status(aug17_1000_wib);
        assert_eq!(hol.wib_date, "2026-08-17");
        assert!(!hol.is_trading_day);
        assert!(hol.holiday_name.is_some());

        // 2026-12-04 07:30Z = 14:30 WIB Friday -> Session II Open (Fri)
        let dec04_1430_wib = 1_796_369_400_000;
        let fri = idx_session_status(dec04_1430_wib);
        assert_eq!(fri.wib_date, "2026-12-04");
        assert!(fri.is_trading_day);
        assert_eq!(fri.session_state, "Session II Open (Fri)");

        // Fraksi Harga ticks
        assert_eq!(idx_tick_size(150.0), 1.0);
        assert_eq!(idx_tick_size(400.0), 2.0);
        assert_eq!(idx_tick_size(1500.0), 5.0);
        assert_eq!(idx_tick_size(4500.0), 10.0); // e.g. TLKM
        assert_eq!(idx_tick_size(6100.0), 25.0); // e.g. BBCA
        assert_eq!(align_idx_tick(6112.0), 6100.0);
    }
}
