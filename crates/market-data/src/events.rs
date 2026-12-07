//! Bounded event bus, cancellation flags, order-book sequence reconstructor, and reconnect helpers.

use market_plus_domain::{
    Bar, BookLevel, EventEnvelope, Interval, MarketError, MarketEvent, OrderBookDelta,
    OrderBookSnapshot,
};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

/// Bounded event bus with dedupe tracking and backpressure visibility.
#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<EventEnvelope<MarketEvent>>,
    seen_ids: Arc<Mutex<VecDeque<String>>>,
    seen_set: Arc<Mutex<HashSet<String>>>,
    max_seen: usize,
    dropped_or_deduped: Arc<AtomicU64>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(16));
        Self {
            sender,
            seen_ids: Arc::new(Mutex::new(VecDeque::new())),
            seen_set: Arc::new(Mutex::new(HashSet::new())),
            max_seen: 4096,
            dropped_or_deduped: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<EventEnvelope<MarketEvent>> {
        self.sender.subscribe()
    }

    /// Publishes an event if not already seen. Returns `Ok(true)` if published, `Ok(false)` if deduped.
    pub fn publish(&self, env: EventEnvelope<MarketEvent>) -> Result<bool, MarketError> {
        {
            let mut set = self
                .seen_set
                .lock()
                .map_err(|_| MarketError::Internal("dedupe lock poisoned".into()))?;
            let mut q = self
                .seen_ids
                .lock()
                .map_err(|_| MarketError::Internal("dedupe queue lock poisoned".into()))?;
            if set.contains(&env.event_id) {
                self.dropped_or_deduped.fetch_add(1, Ordering::Relaxed);
                return Ok(false);
            }
            set.insert(env.event_id.clone());
            q.push_back(env.event_id.clone());
            while q.len() > self.max_seen {
                if let Some(old) = q.pop_front() {
                    set.remove(&old);
                }
            }
        }
        let _ = self.sender.send(env);
        Ok(true)
    }

    pub fn deduped_count(&self) -> u64 {
        self.dropped_or_deduped.load(Ordering::Relaxed)
    }
}

/// Registry of explicit cancellation flags for long-running async jobs.
#[derive(Clone, Default)]
pub struct CancellationRegistry {
    tokens: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
}

impl CancellationRegistry {
    pub fn register(&self, job_id: &str) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut map) = self.tokens.lock() {
            map.insert(job_id.to_string(), flag.clone());
        }
        flag
    }

    pub fn cancel(&self, job_id: &str) -> bool {
        if let Ok(map) = self.tokens.lock() {
            if let Some(flag) = map.get(job_id) {
                flag.store(true, Ordering::SeqCst);
                return true;
            }
        }
        false
    }

    pub fn remove(&self, job_id: &str) {
        if let Ok(mut map) = self.tokens.lock() {
            map.remove(job_id);
        }
    }
}

/// Sequence-checked order-book reconstructor (ADR-003). Never silently drops gaps.
#[derive(Debug, Default)]
pub struct OrderBookReconstructor {
    last_sequence: Option<u64>,
    bids: BTreeMap<String, Decimal>,
    asks: BTreeMap<String, Decimal>,
    invalidated: bool,
}

impl OrderBookReconstructor {
    pub fn apply_snapshot(&mut self, snap: &OrderBookSnapshot) {
        self.bids.clear();
        self.asks.clear();
        for b in &snap.bids {
            if b.quantity > Decimal::ZERO {
                self.bids.insert(pad_price_key(b.price), b.quantity);
            }
        }
        for a in &snap.asks {
            if a.quantity > Decimal::ZERO {
                self.asks.insert(pad_price_key(a.price), a.quantity);
            }
        }
        self.last_sequence = Some(snap.sequence);
        self.invalidated = false;
    }

    pub fn apply_delta(&mut self, delta: &OrderBookDelta) -> Result<(), MarketError> {
        let Some(last) = self.last_sequence else {
            self.invalidated = true;
            return Err(MarketError::Gap(
                "Delta received before initial order-book snapshot".into(),
            ));
        };
        if self.invalidated {
            return Err(MarketError::Gap(
                "Order book is invalidated; snapshot resync required".into(),
            ));
        }
        // Ignore stale deltas already covered by snapshot
        if delta.final_sequence <= last {
            return Ok(());
        }
        let expected_next = last + 1;
        if delta.first_sequence > expected_next {
            self.invalidated = true;
            self.bids.clear();
            self.asks.clear();
            return Err(MarketError::Gap(format!(
                "Order-book sequence gap: expected <= {expected_next}, got {}",
                delta.first_sequence
            )));
        }
        for b in &delta.bids {
            let k = pad_price_key(b.price);
            if b.quantity <= Decimal::ZERO {
                self.bids.remove(&k);
            } else {
                self.bids.insert(k, b.quantity);
            }
        }
        for a in &delta.asks {
            let k = pad_price_key(a.price);
            if a.quantity <= Decimal::ZERO {
                self.asks.remove(&k);
            } else {
                self.asks.insert(k, a.quantity);
            }
        }
        self.last_sequence = Some(delta.final_sequence);
        Ok(())
    }

    pub fn is_valid(&self) -> bool {
        !self.invalidated && self.last_sequence.is_some()
    }

    pub fn sequence(&self) -> Option<u64> {
        self.last_sequence
    }

    pub fn top_levels(&self, depth: usize) -> (Vec<BookLevel>, Vec<BookLevel>) {
        let bids = self
            .bids
            .iter()
            .rev()
            .take(depth)
            .filter_map(|(k, q)| {
                Decimal::from_str(k.trim_start_matches('0'))
                    .ok()
                    .map(|p| BookLevel {
                        price: p,
                        quantity: *q,
                    })
            })
            .collect();
        let asks = self
            .asks
            .iter()
            .take(depth)
            .filter_map(|(k, q)| {
                Decimal::from_str(k.trim_start_matches('0'))
                    .ok()
                    .map(|p| BookLevel {
                        price: p,
                        quantity: *q,
                    })
            })
            .collect();
        (bids, asks)
    }
}

fn pad_price_key(p: Decimal) -> String {
    let s = p.normalize().to_string();
    let (int_part, frac_part) = match s.split_once('.') {
        Some((i, f)) => (i, f),
        None => (s.as_str(), ""),
    };
    if frac_part.is_empty() {
        format!("{int_part:0>18}")
    } else {
        format!("{int_part:0>18}.{frac_part}")
    }
}

/// Deterministic exponential backoff with bounded jitter for WebSocket reconnects.
pub fn compute_reconnect_backoff_ms(attempt: u32, base_ms: u64, max_ms: u64) -> u64 {
    let exp = 1u64.checked_shl(attempt.min(10)).unwrap_or(1024);
    let raw = base_ms.saturating_mul(exp).min(max_ms);
    let jitter = (attempt as u64 * 137) % (raw / 4 + 1);
    (raw + jitter).min(max_ms)
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StreamKlineUpdate {
    pub event_ts: i64,
    pub bar: Bar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KlineStreamMessage {
    Connected {
        reconnected: bool,
    },
    Tick(StreamKlineUpdate),
    Gap {
        expected_open_ts: i64,
        got_open_ts: i64,
    },
    Reconnecting {
        attempt: u32,
        wait_ms: u64,
        reason: String,
    },
}

/// Detects skipped kline intervals between successive stream packets.
pub fn detect_kline_gap(
    prev_open_ts: Option<i64>,
    next_open_ts: i64,
    interval: Interval,
) -> Option<(u64, u64)> {
    let prev = prev_open_ts?;
    let max_step = match interval {
        Interval::Mo1 => 32 * 86_400_000,
        other => other.duration_ms(),
    };
    if next_open_ts > prev.saturating_add(max_step) {
        let expected = prev.saturating_add(interval.duration_ms()).max(0) as u64;
        Some((expected, next_open_ts.max(0) as u64))
    } else {
        None
    }
}
