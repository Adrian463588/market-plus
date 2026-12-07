//! Read-only credential stores, provider rate budgeting, and hardened HTTP retry client.

use crate::events::compute_reconnect_backoff_ms;
use market_plus_domain::{MarketError, SecretStore};
use reqwest::Client;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// In-memory secret store for tests or platforms injecting Keystore externally.
#[derive(Default)]
pub struct InMemorySecretStore {
    map: Mutex<HashMap<String, String>>,
}

impl SecretStore for InMemorySecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, MarketError> {
        let guard = self
            .map
            .lock()
            .map_err(|_| MarketError::Internal("secret lock poisoned".into()))?;
        Ok(guard.get(key).cloned())
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), MarketError> {
        let mut guard = self
            .map
            .lock()
            .map_err(|_| MarketError::Internal("secret lock poisoned".into()))?;
        guard.insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn delete_secret(&self, key: &str) -> Result<(), MarketError> {
        let mut guard = self
            .map
            .lock()
            .map_err(|_| MarketError::Internal("secret lock poisoned".into()))?;
        guard.remove(key);
        Ok(())
    }
}

#[cfg(not(target_os = "android"))]
pub struct OsSecretStore {
    service_name: String,
}

#[cfg(not(target_os = "android"))]
impl Default for OsSecretStore {
    fn default() -> Self {
        Self {
            service_name: "com.adriansyahabidin.marketplus".into(),
        }
    }
}

#[cfg(not(target_os = "android"))]
impl SecretStore for OsSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, MarketError> {
        let entry = keyring::Entry::new(&self.service_name, key)
            .map_err(|e| MarketError::Internal(format!("Keyring init failed: {e}")))?;
        match entry.get_password() {
            Ok(val) => Ok(Some(val)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(MarketError::Unauthorized(format!(
                "Credential store read error: {e}"
            ))),
        }
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), MarketError> {
        if value.trim().is_empty() {
            return Err(MarketError::InvalidInput(
                "Secret value cannot be empty".into(),
            ));
        }
        let entry = keyring::Entry::new(&self.service_name, key)
            .map_err(|e| MarketError::Internal(format!("Keyring init failed: {e}")))?;
        entry
            .set_password(value)
            .map_err(|e| MarketError::Internal(format!("Credential store write error: {e}")))
    }

    fn delete_secret(&self, key: &str) -> Result<(), MarketError> {
        let entry = keyring::Entry::new(&self.service_name, key)
            .map_err(|e| MarketError::Internal(format!("Keyring init failed: {e}")))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(MarketError::Internal(format!(
                "Credential store delete error: {e}"
            ))),
        }
    }
}

/// Sliding-window per-provider rate budget tracker (60-second window).
#[derive(Debug, Clone)]
pub struct ProviderRateBudget {
    max_per_min: usize,
    timestamps_ms: Arc<Mutex<VecDeque<i64>>>,
}

impl ProviderRateBudget {
    pub fn new(max_per_min: usize) -> Self {
        Self {
            max_per_min: max_per_min.max(1),
            timestamps_ms: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    pub fn try_acquire(&self, provider_id: &str) -> Result<(), MarketError> {
        let now = chrono::Utc::now().timestamp_millis();
        self.try_acquire_at(provider_id, now)
    }

    pub fn try_acquire_at(&self, provider_id: &str, now_ms: i64) -> Result<(), MarketError> {
        let mut q = self
            .timestamps_ms
            .lock()
            .map_err(|_| MarketError::Internal("rate budget lock poisoned".into()))?;
        let cutoff = now_ms - 60_000;
        while q.front().map(|&t| t <= cutoff).unwrap_or(false) {
            q.pop_front();
        }
        if q.len() >= self.max_per_min {
            return Err(MarketError::RateLimited(format!(
                "Local rate budget reached for {provider_id} ({}/min)",
                self.max_per_min
            )));
        }
        q.push_back(now_ms);
        Ok(())
    }
}

/// Validates that any user-supplied API credential declares no trading/withdrawal capability.
/// Market Plus is strictly an analysis tool and refuses execution or transfer permissions.
pub fn validate_readonly_provider_key(key_name: &str, value: &str) -> Result<(), MarketError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(MarketError::InvalidInput(
            "API key value cannot be empty".into(),
        ));
    }
    let lower = trimmed.to_lowercase();
    let forbidden_markers = [
        "trade",
        "withdraw",
        "transfer",
        "place_order",
        "create_order",
        "execute",
        "margin_borrow",
        "futures_write",
        "spot_trade",
        "order:write",
    ];
    if let Some(found) = forbidden_markers.iter().find(|m| lower.contains(**m)) {
        return Err(MarketError::Unauthorized(format!(
            "Refused key for '{key_name}': permission marker '{found}' indicates trading or withdrawal access. Only read-only market-data keys are permitted."
        )));
    }
    Ok(())
}

/// Builds an HTTP client with bounded connect/total timeouts and custom CA bundle from `SSL_CERT_FILE`.
pub(crate) fn build_http_client(user_agent: &str, timeout_secs: u64) -> Client {
    let mut builder = Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(timeout_secs.max(15)))
        .user_agent(user_agent);
    if let Ok(ca_path) = std::env::var("SSL_CERT_FILE") {
        if let Ok(bytes) = std::fs::read(&ca_path) {
            if let Ok(certs) = reqwest::Certificate::from_pem_bundle(&bytes) {
                for cert in certs {
                    builder = builder.add_root_certificate(cert);
                }
            } else if let Ok(cert) = reqwest::Certificate::from_pem(&bytes) {
                builder = builder.add_root_certificate(cert);
            }
        }
    }
    builder.build().unwrap_or_else(|_| Client::new())
}

/// Returns `true` when an HTTP status warrants a short jittered backoff retry.
pub fn should_retry_http_status(status: reqwest::StatusCode) -> bool {
    status.is_server_error() || status.as_u16() == 429 || status.as_u16() == 408
}

/// Sends a GET request up to 3 attempts with deterministic exponential backoff + bounded jitter.
pub(crate) async fn send_get_with_retry(
    client: &Client,
    url: &str,
) -> Result<reqwest::Response, reqwest::Error> {
    let max_attempts = 3u32;
    let mut attempt = 0u32;
    loop {
        match client.get(url).send().await {
            Ok(resp) if should_retry_http_status(resp.status()) && attempt + 1 < max_attempts => {
                let retry_after_ms = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .map(|secs| secs.saturating_mul(1000).min(5_000));
                let wait_ms = retry_after_ms
                    .unwrap_or_else(|| compute_reconnect_backoff_ms(attempt, 350, 2_500));
                attempt += 1;
                tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            }
            Ok(resp) => return Ok(resp),
            Err(_err) if attempt + 1 < max_attempts => {
                let wait_ms = compute_reconnect_backoff_ms(attempt, 350, 2_500);
                attempt += 1;
                tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            }
            Err(err) => return Err(err),
        }
    }
}
