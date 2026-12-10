//! Authorized market-data adapters, bounded event bus, sequence-gap recovery,
//! OS credential vault integration, and authorized CSV/JSON importers.

mod allowlist;
mod crypto;
mod events;
mod fx;
mod idx;
mod indodax;
mod news;
mod quality;
mod secrets;
mod tet;
mod yahoo;

#[cfg(test)]
mod tests;

pub use allowlist::{validate_loopback_ollama_url, validate_outbound_url, CircuitBreaker};
pub use crypto::{
    merge_repaired_klines, AggTrade, BinanceProvider, DerivativesSnapshot, DerivativesStatPoint,
    GateDerivativesProvider, GateSpotProvider,
};
pub use events::{
    compute_reconnect_backoff_ms, detect_kline_gap, CancellationRegistry, EventBus,
    KlineStreamMessage, OrderBookReconstructor, StreamKlineUpdate,
};
pub use fx::{cross_check_ecb_rate, FxProvider, TwelveDataFxProvider};
pub use idx::IdxAdapter;
pub use indodax::IndodaxProvider;
pub use news::{FearGreedPoint, NewsSentimentFeed};
pub use quality::{evaluate_bar_quality, DataQualityReport};
#[cfg(not(target_os = "android"))]
pub use secrets::OsSecretStore;
pub use secrets::{
    should_retry_http_status, validate_readonly_provider_key, InMemorySecretStore,
    ProviderRateBudget,
};
pub use tet::{NormalizedBarSeries, ProviderProvenance, TetProvider};
pub use yahoo::YahooPublicProvider;
