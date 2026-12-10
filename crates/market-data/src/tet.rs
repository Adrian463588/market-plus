//! OpenBB-inspired Transform-Extract-Transform (TET) provider boundary with strict provenance.

use async_trait::async_trait;
use market_plus_domain::{Bar, InstrumentId, Interval, MarketError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderProvenance {
    pub source: String,
    pub fetched_at: i64,
    pub adjusted: bool,
    pub repaired: bool,
    pub raw_payload_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedBarSeries {
    pub bars: Vec<Bar>,
    pub provenance: ProviderProvenance,
    pub warnings: Vec<String>,
}

/// Uniform provider boundary (`transform_query -> extract -> transform_data`).
#[async_trait]
pub trait TetProvider: Send + Sync {
    type Query: Send + Sync;

    fn provider_id(&self) -> &'static str;
    fn transform_query(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Self::Query, MarketError>;
    async fn extract(&self, query: &Self::Query) -> Result<String, MarketError>;
    fn transform_data(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        raw_payload: &str,
        fetched_at: i64,
    ) -> Result<NormalizedBarSeries, MarketError>;
}
