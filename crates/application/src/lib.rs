//! Application facade coordinating storage, authorized market providers,
//! event bus, cancellation, diagnostics, and downstream quant/AI engines.

use market_plus_domain::{
    AssetClass, Bar, Drawing, Instrument, InstrumentId, Interval, MarketDataProvider, MarketError,
    ProviderStatus, SecretStore,
};
use market_plus_market_data::{
    BinanceProvider, CancellationRegistry, EventBus, FxProvider, IdxAdapter, InMemorySecretStore,
    NewsSentimentFeed,
};
use market_plus_storage::{EncryptedExportEnvelope, SqliteResearchStore};
use rust_decimal::Decimal;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone)]
pub struct MarketPlusEngine {
    pub store: SqliteResearchStore,
    pub bus: EventBus,
    pub cancellations: CancellationRegistry,
    pub secrets: Arc<dyn SecretStore>,
    pub binance: Arc<BinanceProvider>,
    pub fx: Arc<FxProvider>,
    pub idx: Arc<IdxAdapter>,
    pub news: Arc<NewsSentimentFeed>,
}

impl MarketPlusEngine {
    pub fn open_with_secrets(
        db_path: Option<&Path>,
        secrets: Arc<dyn SecretStore>,
    ) -> Result<Self, MarketError> {
        let store = match db_path {
            Some(p) => SqliteResearchStore::open_file(p)?,
            None => SqliteResearchStore::open_in_memory()?,
        };
        let binance = Arc::new(BinanceProvider::default());
        let fx = Arc::new(FxProvider::new(secrets.clone()));
        let idx = Arc::new(IdxAdapter::new(secrets.clone()));
        let news = Arc::new(NewsSentimentFeed::default());
        let engine = Self {
            store,
            bus: EventBus::new(1024),
            cancellations: CancellationRegistry::default(),
            secrets,
            binance,
            fx,
            idx,
            news,
        };
        engine.seed_known_instruments()?;
        Ok(engine)
    }

    pub fn open_in_memory() -> Result<Self, MarketError> {
        Self::open_with_secrets(None, Arc::new(InMemorySecretStore::default()))
    }

    fn seed_known_instruments(&self) -> Result<(), MarketError> {
        // Seed canonical instrument metadata only (never fake prices!).
        let defaults = [
            Instrument {
                id: InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT")?,
                name: "Bitcoin / Tether USD".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::new(1, 5),
                timezone: "UTC".into(),
                sector: Some("Layer-1 Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "ETHUSDT", AssetClass::Crypto, "USDT")?,
                name: "Ethereum / Tether USD".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::new(1, 4),
                timezone: "UTC".into(),
                sector: Some("Smart Contract Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("FX_REF", "USDIDR", AssetClass::Fx, "IDR")?,
                name: "US Dollar / Indonesian Rupiah (ECB Reference)".into(),
                tick_size: Decimal::ONE,
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("FX Reference".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR")?,
                name: "Bank Central Asia Tbk".into(),
                tick_size: Decimal::from(25),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("IDX", "BBRI", AssetClass::Equity, "IDR")?,
                name: "Bank Rakyat Indonesia (Persero) Tbk".into(),
                tick_size: Decimal::from(10),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("IDX", "BMRI", AssetClass::Equity, "IDR")?,
                name: "Bank Mandiri (Persero) Tbk".into(),
                tick_size: Decimal::from(25),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            },
        ];
        for inst in defaults {
            self.store.upsert_instrument(&inst)?;
        }
        Ok(())
    }

    pub fn list_instruments(
        &self,
        asset_class: Option<AssetClass>,
    ) -> Result<Vec<Instrument>, MarketError> {
        self.store.list_instruments(asset_class)
    }

    pub fn get_bars(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        as_of_ts: Option<i64>,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        self.store
            .query_bars(instrument_id, interval, as_of_ts, limit)
    }

    pub async fn refresh_bars(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        let bars = match instrument_id.asset_class {
            AssetClass::Crypto => {
                self.binance
                    .fetch_history(instrument_id, interval, limit)
                    .await?
            }
            AssetClass::Fx => {
                self.fx
                    .fetch_history(instrument_id, interval, limit)
                    .await?
            }
            AssetClass::Equity | AssetClass::Index => {
                self.idx.fetch_licensed_history(instrument_id).await?
            }
        };
        self.store.upsert_bars(&bars)?;
        Ok(bars)
    }

    pub fn import_idx_ohlcv_csv(
        &self,
        instrument_id: &InstrumentId,
        csv_path: &Path,
    ) -> Result<usize, MarketError> {
        let content = IdxAdapter::read_authorized_file(csv_path)?;
        let bars = IdxAdapter::parse_ohlcv_csv(
            instrument_id,
            &content,
            chrono::Utc::now().timestamp_millis(),
        )?;
        self.store.upsert_bars(&bars)
    }

    pub fn save_drawing(&self, drawing: &Drawing) -> Result<(), MarketError> {
        self.store.save_drawing(drawing)
    }

    pub fn list_drawings(
        &self,
        instrument_id: &InstrumentId,
        interval: Option<Interval>,
    ) -> Result<Vec<Drawing>, MarketError> {
        self.store.list_drawings(instrument_id, interval)
    }

    pub fn delete_drawing(&self, drawing_id: &str) -> Result<bool, MarketError> {
        self.store.delete_drawing(drawing_id)
    }

    pub fn provider_statuses(&self) -> Vec<ProviderStatus> {
        vec![self.binance.status(), self.fx.status(), self.idx.status()]
    }

    pub fn set_provider_credential(&self, key_name: &str, value: &str) -> Result<(), MarketError> {
        let allowed = [
            "idx_licensed_api_key",
            "oanda_v20_api_key",
            "coingecko_api_key",
        ];
        if !allowed.contains(&key_name) {
            return Err(MarketError::InvalidInput(format!(
                "Unsupported credential key '{key_name}'"
            )));
        }
        self.secrets.set_secret(key_name, value)
    }

    pub fn export_encrypted_bundle(
        &self,
        passphrase: &str,
    ) -> Result<EncryptedExportEnvelope, MarketError> {
        self.store.export_encrypted_bundle(passphrase)
    }

    pub fn import_encrypted_bundle(
        &self,
        envelope: &EncryptedExportEnvelope,
        passphrase: &str,
    ) -> Result<usize, MarketError> {
        self.store.import_encrypted_bundle(envelope, passphrase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_seeds_metadata_without_fake_bars() {
        let engine = MarketPlusEngine::open_in_memory().unwrap();
        let instruments = engine.list_instruments(None).unwrap();
        assert!(instruments.len() >= 6);
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        // Zero fabricated bars exist before authorized import
        let bars = engine.get_bars(&bbca, Interval::D1, None, 100).unwrap();
        assert!(bars.is_empty());
    }
}
