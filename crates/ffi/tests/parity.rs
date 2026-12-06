use market_plus_application::MarketPlusEngine;
use market_plus_domain::{AssetClass, InstrumentId, Interval, MarketError, SecretStore};
use market_plus_ffi::MobileEngine;
use market_plus_strategy::StrategySpec;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct TestSecretStore(Mutex<HashMap<String, String>>);

impl SecretStore for TestSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, MarketError> {
        Ok(self.0.lock().ok().and_then(|m| m.get(key).cloned()))
    }
    fn set_secret(&self, key: &str, value: &str) -> Result<(), MarketError> {
        if let Ok(mut m) = self.0.lock() {
            m.insert(key.to_string(), value.to_string());
        }
        Ok(())
    }
    fn delete_secret(&self, key: &str) -> Result<(), MarketError> {
        if let Ok(mut m) = self.0.lock() {
            m.remove(key);
        }
        Ok(())
    }
}

#[test]
fn desktop_engine_and_android_uniffi_produce_identical_signals_and_safe_exports() {
    let tmp_dir = std::env::temp_dir().join(format!(
        "mp_parity_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let db_path = tmp_dir.join("parity.sqlite");

    let csv_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests")
        .join("fixtures")
        .join("idx_bbca_ohlcv.csv");

    let desktop =
        MarketPlusEngine::open_with_secrets(Some(&db_path), Arc::new(TestSecretStore::default()))
            .unwrap();
    desktop
        .set_provider_credential("idx_licensed_api_key", "SECRET_SHOULD_NOT_EXPORT")
        .unwrap();

    let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
    let count = desktop.import_idx_ohlcv_csv(&bbca, &csv_path).unwrap();
    assert_eq!(count, 90);

    let desktop_sig = desktop
        .evaluate_signal(
            &bbca,
            Interval::D1,
            &StrategySpec::default(),
            None,
            365 * 86_400_000,
        )
        .unwrap();

    // Open same SQLite DB through Android UniFFI MobileEngine
    let mobile = MobileEngine::open(db_path.to_string_lossy().to_string()).unwrap();
    let mobile_sig = mobile
        .evaluate_signal("IDX:BBCA:equity:IDR".into(), "1d".into())
        .unwrap();

    assert_eq!(
        format!("{:?}", desktop_sig.direction).to_lowercase(),
        mobile_sig.direction
    );
    assert_eq!(desktop_sig.score, mobile_sig.score);
    assert_eq!(desktop_sig.strategy_version, mobile_sig.strategy_version);
    assert_eq!(
        desktop_sig.invalidation_price.map(|d| d.to_string()),
        mobile_sig.invalidation_price
    );

    // Recommendation Journal parity between desktop engine and Android UniFFI
    let d_tr = desktop.evaluate_journal(10).unwrap();
    let m_tr_json = mobile.evaluate_journal_json(10).unwrap();
    let m_tr: market_plus_storage::JournalTrackRecord = serde_json::from_str(&m_tr_json).unwrap();
    assert_eq!(d_tr.total_logged, m_tr.total_logged);
    assert_eq!(d_tr.wins, m_tr.wins);
    assert_eq!(d_tr.losses, m_tr.losses);

    // Alert rules round-trip via FFI
    let rule = mobile
        .create_alert_rule("IDX:BBCA:equity:IDR".into(), "price_above".into(), 10500.0)
        .unwrap();
    assert_eq!(rule.condition_type, "price_above");
    let triggered_json = mobile
        .evaluate_alerts_json("IDX:BBCA:equity:IDR".into(), "1d".into())
        .unwrap();
    assert!(triggered_json.contains(&rule.id));

    // Encrypted bundle export/import never leaks secret strings
    let exported = mobile
        .export_encrypted_bundle_json("parity-pass-123".into())
        .unwrap();
    assert!(!exported.contains("SECRET_SHOULD_NOT_EXPORT"));

    // Dynamic search & full drawing world-coordinate persistence parity
    let search_json = mobile
        .search_instruments_json("AUDJPY".into(), Some("fx".into()))
        .unwrap();
    assert!(search_json.contains("FX_REF:AUDJPY:fx:JPY") || search_json.contains("AUDJPY"));

    let draw_json = serde_json::json!({
        "id": "parity-channel-1",
        "instrument_id": bbca,
        "interval": "30m",
        "workspace_id": "default",
        "drawing_type": "channel",
        "anchors": [
            {"ts": 1_700_000_000_000i64, "price": "9100"},
            {"ts": 1_700_086_400_000i64, "price": "9400"},
            {"ts": 1_700_086_400_000i64, "price": "9250"}
        ],
        "style_json": {"color": "#38bdf8", "width": 2},
        "note": "Parallel channel parity",
        "locked": false,
        "hidden": false,
        "z_order": 1,
        "revision": 1,
        "updated_ts": 1_700_086_400_001i64
    })
    .to_string();
    mobile.save_drawing_json(draw_json).unwrap();
    let listed = mobile
        .list_drawings_json("IDX:BBCA:equity:IDR".into(), Some("30m".into()))
        .unwrap();
    assert!(listed.contains("parity-channel-1"));
    assert!(listed.contains("channel"));
    let other_symbol_drawings = mobile
        .list_drawings_json("BINANCE:SOLUSDT:crypto:USDT".into(), Some("30m".into()))
        .unwrap();
    assert!(!other_symbol_drawings.contains("parity-channel-1"));
    assert!(mobile.delete_drawing("parity-channel-1".into()).unwrap());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
