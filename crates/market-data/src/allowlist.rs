//! Outbound host allowlist, loopback-only AI enforcement, and per-host circuit breaker.

use market_plus_domain::MarketError;
use reqwest::Url;
use std::sync::Mutex;

const ALLOWED_HOSTS: &[&str] = &[
    "query1.finance.yahoo.com",
    "query2.finance.yahoo.com",
    "fc.yahoo.com",
    "feeds.finance.yahoo.com",
    "finance.yahoo.com",
    "api.binance.com",
    "data-api.binance.vision",
    "stream.binance.com",
    "data-stream.binance.vision",
    "api.gateio.ws",
    "indodax.com",
    "www.ecb.europa.eu",
    "api.frankfurter.app",
    "api.twelvedata.com",
    "web.ksei.co.id",
    "api.gold-api.com",
    "api.alternative.me",
    "cointelegraph.com",
    "127.0.0.1",
    "localhost",
    "::1",
];

/// Verifies an outbound URL points strictly to an allowlisted host or local test loopback.
pub fn validate_outbound_url(raw_url: &str) -> Result<(), MarketError> {
    let parsed = Url::parse(raw_url)
        .map_err(|e| MarketError::InvalidInput(format!("Malformed URL '{raw_url}': {e}")))?;
    let host = parsed
        .host_str()
        .ok_or_else(|| MarketError::InvalidInput("URL missing host".into()))?
        .to_ascii_lowercase();
    let trimmed = host.trim_matches(['[', ']']);
    if ALLOWED_HOSTS.contains(&trimmed) {
        return Ok(());
    }
    Err(MarketError::Unauthorized(format!(
        "Outbound host '{trimmed}' is not in the Market Plus allowlist"
    )))
}

/// Strictly enforces loopback-only endpoints for local Ollama AI inference.
pub fn validate_loopback_ollama_url(raw_url: &str) -> Result<(), MarketError> {
    let parsed = Url::parse(raw_url)
        .map_err(|e| MarketError::InvalidInput(format!("Invalid Ollama URL '{raw_url}': {e}")))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(MarketError::Unauthorized(
            "Ollama URL must use http/https".into(),
        ));
    }
    let host = parsed
        .host_str()
        .unwrap_or("")
        .trim_matches(['[', ']'])
        .to_ascii_lowercase();
    if host == "127.0.0.1" || host == "localhost" || host == "::1" {
        return Ok(());
    }
    Err(MarketError::Unauthorized(format!(
        "Remote AI host '{host}' blocked: Market Plus permits loopback Ollama only"
    )))
}

/// Sliding failure-count circuit breaker per remote host.
#[derive(Debug)]
pub struct CircuitBreaker {
    failure_threshold: u32,
    cooldown_ms: i64,
    state: Mutex<(u32, Option<i64>)>,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, cooldown_ms: i64) -> Self {
        Self {
            failure_threshold: failure_threshold.max(1),
            cooldown_ms: cooldown_ms.max(1_000),
            state: Mutex::new((0, None)),
        }
    }

    pub fn allow_request(&self, now_ms: i64) -> bool {
        let Ok(mut guard) = self.state.lock() else {
            return true;
        };
        if let Some(opened_at) = guard.1 {
            if now_ms - opened_at < self.cooldown_ms {
                return false;
            }
            // Half-open reset after cooldown expires
            guard.1 = None;
            guard.0 = 0;
        }
        true
    }

    pub fn record_success(&self) {
        if let Ok(mut guard) = self.state.lock() {
            *guard = (0, None);
        }
    }

    pub fn record_failure(&self, now_ms: i64) {
        if let Ok(mut guard) = self.state.lock() {
            guard.0 = guard.0.saturating_add(1);
            if guard.0 >= self.failure_threshold {
                guard.1 = Some(now_ms);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_permits_verified_hosts_and_blocks_unknown() {
        assert!(
            validate_outbound_url("https://query1.finance.yahoo.com/v8/finance/chart/BBCA.JK")
                .is_ok()
        );
        assert!(validate_outbound_url("https://data-api.binance.vision/api/v3/klines").is_ok());
        assert!(validate_outbound_url("http://127.0.0.1:11434/api/tags").is_ok());
        assert!(validate_outbound_url("https://api.openai.com/v1/chat/completions").is_err());
    }

    #[test]
    fn ollama_loopback_blocks_remote_hosts() {
        assert!(validate_loopback_ollama_url("http://127.0.0.1:11434").is_ok());
        assert!(validate_loopback_ollama_url("http://localhost:11434").is_ok());
        assert!(validate_loopback_ollama_url("https://ollama.com:443").is_err());
    }

    #[test]
    fn circuit_breaker_opens_and_recovers_after_cooldown() {
        let cb = CircuitBreaker::new(2, 5_000);
        assert!(cb.allow_request(1_000));
        cb.record_failure(1_000);
        assert!(cb.allow_request(1_100));
        cb.record_failure(1_200);
        assert!(!cb.allow_request(2_000));
        assert!(cb.allow_request(7_000));
    }
}
