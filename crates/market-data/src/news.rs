//! Public RSS/Atom news feeds and Crypto Fear & Greed sentiment ingestion.

use crate::secrets::{build_http_client, send_get_with_retry};
use market_plus_domain::{sha256_hex, MarketError, NewsDocument};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

/// Public Fear & Greed + RSS/Atom news parser with deduplication.
pub struct NewsSentimentFeed {
    client: Client,
}

impl Default for NewsSentimentFeed {
    fn default() -> Self {
        Self {
            client: build_http_client("MarketPlus/2.3", 12),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FearGreedPoint {
    pub value: u32,
    pub classification: String,
    pub timestamp_sec: i64,
}

impl NewsSentimentFeed {
    pub async fn fetch_rss_feed(
        &self,
        source_name: &str,
        url: &str,
        language: &str,
    ) -> Result<Vec<NewsDocument>, MarketError> {
        let resp = send_get_with_retry(&self.client, url)
            .await
            .map_err(|e| MarketError::Offline(format!("RSS fetch failed ({source_name}): {e}")))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(MarketError::Internal(format!(
                "RSS HTTP {status} from {source_name}"
            )));
        }
        let xml = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        let now = chrono::Utc::now().timestamp_millis();
        Ok(Self::parse_rss_items(source_name, &xml, language, now))
    }

    pub async fn fetch_fear_and_greed(
        &self,
        limit: usize,
    ) -> Result<Vec<FearGreedPoint>, MarketError> {
        #[derive(Deserialize)]
        struct Entry {
            value: String,
            value_classification: String,
            timestamp: String,
        }
        #[derive(Deserialize)]
        struct Resp {
            data: Vec<Entry>,
        }
        let url = format!(
            "https://api.alternative.me/fng/?limit={}",
            limit.clamp(1, 30)
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| MarketError::Offline(format!("Fear & Greed fetch failed: {e}")))?;
        let parsed: Resp = resp
            .json()
            .await
            .map_err(|e| MarketError::InvalidInput(format!("FNG JSON error: {e}")))?;
        Ok(parsed
            .data
            .into_iter()
            .filter_map(|e| {
                Some(FearGreedPoint {
                    value: e.value.parse().ok()?,
                    classification: e.value_classification,
                    timestamp_sec: e.timestamp.parse().ok()?,
                })
            })
            .collect())
    }

    /// Parses simple RSS `<item>` feeds and deduplicates by normalized title+url hash.
    pub fn parse_rss_items(
        source_name: &str,
        xml: &str,
        language: &str,
        received_ts: i64,
    ) -> Vec<NewsDocument> {
        let mut docs = Vec::new();
        let mut seen_hashes = HashSet::new();
        for chunk in xml.split("<item>").skip(1) {
            let end = chunk.find("</item>").unwrap_or(chunk.len());
            let item = &chunk[..end];
            let title = clean_rss_text(&extract_tag(item, "title").unwrap_or_default(), 200);
            let link = extract_tag(item, "link").unwrap_or_default();
            let desc = clean_rss_text(&extract_tag(item, "description").unwrap_or_default(), 320);
            let published_ts = extract_tag(item, "pubDate")
                .and_then(|raw| parse_rss_timestamp_ms(&raw))
                .unwrap_or(received_ts);
            if title.is_empty() {
                continue;
            }
            let hash =
                sha256_hex(format!("{}|{}", title.to_lowercase().trim(), link.trim()).as_bytes());
            if !seen_hashes.insert(hash.clone()) {
                continue;
            }
            docs.push(NewsDocument {
                id: format!("news-{}", &hash[..16]),
                title,
                source_name: source_name.into(),
                source_url: link,
                published_ts,
                received_ts,
                content_hash: hash,
                summary_text: desc,
                language: language.into(),
                rights: "Authorized public RSS summary".into(),
                instrument_tags: Vec::new(),
            });
        }
        docs
    }
}

fn parse_rss_timestamp_ms(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if let Ok(dt) = chrono::DateTime::parse_from_rfc2822(trimmed)
        .or_else(|_| chrono::DateTime::parse_from_rfc3339(trimmed))
    {
        return Some(dt.timestamp_millis());
    }
    let after_comma = trimmed
        .split_once(',')
        .map(|(_, rest)| rest.trim())
        .unwrap_or(trimmed);
    let tokens: Vec<&str> = after_comma.split_whitespace().collect();
    if tokens.len() >= 4 {
        let joined = tokens[..4].join(" ");
        if let Ok(ndt) = chrono::NaiveDateTime::parse_from_str(&joined, "%d %b %Y %H:%M:%S") {
            return Some(ndt.and_utc().timestamp_millis());
        }
    }
    None
}

fn clean_rss_text(raw: &str, max_chars: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let decoded = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");
    let collapsed: String = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(max_chars).collect()
}

fn extract_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)? + s;
    let raw = xml[s..e].trim();
    let cleaned = raw
        .trim_start_matches("<![CDATA[")
        .trim_end_matches("]]>")
        .trim();
    Some(cleaned.to_string())
}
