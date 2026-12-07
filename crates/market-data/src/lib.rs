//! Authorized market-data adapters, bounded event bus, sequence-gap recovery,
//! OS credential vault integration, and authorized CSV/JSON importers.

mod crypto;
mod events;
mod fx;
mod idx;
mod indodax;
mod news;
mod secrets;
mod yahoo;

#[cfg(test)]
mod tests;

pub use crypto::{
    AggTrade, BinanceProvider, DerivativesSnapshot, DerivativesStatPoint, GateDerivativesProvider,
    GateSpotProvider,
};
pub use events::{
    compute_reconnect_backoff_ms, detect_kline_gap, CancellationRegistry, EventBus,
    KlineStreamMessage, OrderBookReconstructor, StreamKlineUpdate,
};
pub use fx::{FxProvider, TwelveDataFxProvider};
pub use idx::IdxAdapter;
pub use indodax::IndodaxProvider;
pub use news::{FearGreedPoint, NewsSentimentFeed};
#[cfg(not(target_os = "android"))]
pub use secrets::OsSecretStore;
pub use secrets::{
    should_retry_http_status, validate_readonly_provider_key, InMemorySecretStore,
    ProviderRateBudget,
};
pub use yahoo::YahooPublicProvider;
