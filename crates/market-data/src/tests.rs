use super::*;
use market_plus_domain::{
    AssetClass, BookLevel, EventEnvelope, InstrumentId, Interval, MarketError, MarketEvent,
    OrderBookDelta, OrderBookSnapshot, VolumeKind,
};
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[test]
fn binance_stream_validates_origin_and_uses_the_exchange_close_flag() {
    let symbol = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
    let mut packet = serde_json::json!({
        "e": "kline", "E": 1700000040000_i64, "s": "BTCUSDT",
        "k": {
            "s": "BTCUSDT", "i": "1m", "t": 1699999980000_i64, "T": 1700000039999_i64,
            "o": "100", "h": "103", "l": "99", "c": "102", "v": "30.5", "x": false
        }
    });
    let received_ts = 1700000040001;
    let update = BinanceProvider::parse_stream_kline(
        &symbol,
        Interval::M1,
        &packet.to_string(),
        received_ts,
    )
    .unwrap();
    assert_eq!(update.event_ts, 1700000040000);
    assert_eq!(update.bar.received_ts, received_ts);
    assert_eq!(update.bar.close, Decimal::from(102));
    assert_eq!(update.bar.provider_id, "binance_public");
    assert!(!update.bar.is_final);

    packet["k"]["x"] = true.into();
    let closed = BinanceProvider::parse_stream_kline(
        &symbol,
        Interval::M1,
        &packet.to_string(),
        received_ts,
    )
    .unwrap();
    assert!(closed.bar.is_final);
    assert!(BinanceProvider::parse_stream_kline(
        &symbol,
        Interval::M5,
        &packet.to_string(),
        received_ts,
    )
    .is_err());
    packet["k"]["s"] = "ETHUSDT".into();
    assert!(BinanceProvider::parse_stream_kline(
        &symbol,
        Interval::M1,
        &packet.to_string(),
        received_ts,
    )
    .is_err());
}

#[test]
fn binance_stream_rejects_malformed_and_ohlc_violating_packets() {
    let symbol = InstrumentId::new("BINANCE", "SOLUSDT", AssetClass::Crypto, "USDT").unwrap();
    assert!(BinanceProvider::parse_stream_kline(
        &symbol,
        Interval::M1,
        "not-json",
        1_700_000_000_000
    )
    .is_err());
    let invalid_ohlc = serde_json::json!({
        "e": "kline", "E": 1700000040000_i64, "s": "SOLUSDT",
        "k": {
            "s": "SOLUSDT", "i": "1m", "t": 1699999980000_i64, "T": 1700000039999_i64,
            "o": "100", "h": "98", "l": "99", "c": "102", "v": "10", "x": false
        }
    });
    assert!(BinanceProvider::parse_stream_kline(
        &symbol,
        Interval::M1,
        &invalid_ohlc.to_string(),
        1_700_000_000_000
    )
    .is_err());
}

#[test]
fn kline_gap_detector_flags_skipped_intervals_only() {
    assert_eq!(detect_kline_gap(None, 120_000, Interval::M1), None);
    assert_eq!(detect_kline_gap(Some(60_000), 60_000, Interval::M1), None);
    assert_eq!(detect_kline_gap(Some(60_000), 120_000, Interval::M1), None);
    assert_eq!(
        detect_kline_gap(Some(60_000), 240_000, Interval::M1),
        Some((120_000, 240_000))
    );
}

#[tokio::test]
#[ignore = "Requires live Binance WebSocket access"]
async fn live_binance_ws_receives_real_kline_tick() {
    let provider = BinanceProvider::default();
    let symbol = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
    let bus = EventBus::new(16);
    let cancel = Arc::new(AtomicBool::new(false));
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let handle = tokio::spawn({
        let cancel = cancel.clone();
        let symbol = symbol.clone();
        async move {
            provider
                .stream_klines_to_channel(symbol, Interval::M1, bus, cancel, Some(tx))
                .await;
        }
    });
    let tick = tokio::time::timeout(Duration::from_secs(15), async {
        while let Some(msg) = rx.recv().await {
            if let KlineStreamMessage::Tick(u) = msg {
                return Some(u);
            }
        }
        None
    })
    .await
    .expect("timed out waiting for live Binance WS tick")
    .expect("stream ended before receiving tick");
    cancel.store(true, Ordering::SeqCst);
    let _ = handle.await;
    assert_eq!(tick.bar.provider_id, "binance_public");
    assert!(tick.bar.close > Decimal::ZERO);
}

#[test]
fn event_bus_deduplicates_event_ids() {
    let bus = EventBus::new(32);
    let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
    let env = EventEnvelope {
        event_id: "evt-1".into(),
        schema_version: 1,
        source: "binance".into(),
        instrument: Some(id.clone()),
        event_time: 100,
        received_at: 101,
        sequence: Some(1),
        correlation_id: "corr-1".into(),
        payload: MarketEvent::QuoteUpdated {
            instrument_id: id,
            price: Decimal::from(44000),
            ts: 100,
        },
    };
    assert!(bus.publish(env.clone()).unwrap());
    assert!(!bus.publish(env).unwrap());
    assert_eq!(bus.deduped_count(), 1);
}

#[test]
fn orderbook_sequence_gap_invalidates_until_snapshot_resync() {
    let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
    let mut book = OrderBookReconstructor::default();
    book.apply_snapshot(&OrderBookSnapshot {
        instrument_id: id.clone(),
        provider_id: "binance".into(),
        sequence: 100,
        event_ts: 1000,
        received_ts: 1001,
        bids: vec![BookLevel {
            price: Decimal::from(43990),
            quantity: Decimal::from(2),
        }],
        asks: vec![BookLevel {
            price: Decimal::from(44000),
            quantity: Decimal::from(3),
        }],
    });
    assert!(book.is_valid());

    // Contiguous delta succeeds
    book.apply_delta(&OrderBookDelta {
        instrument_id: id.clone(),
        provider_id: "binance".into(),
        first_sequence: 101,
        final_sequence: 102,
        event_ts: 1002,
        received_ts: 1003,
        bids: vec![BookLevel {
            price: Decimal::from(43995),
            quantity: Decimal::from(1),
        }],
        asks: vec![],
    })
    .unwrap();
    assert_eq!(book.sequence(), Some(102));

    // Gap (105 > 103) invalidates book
    let err = book
        .apply_delta(&OrderBookDelta {
            instrument_id: id.clone(),
            provider_id: "binance".into(),
            first_sequence: 105,
            final_sequence: 106,
            event_ts: 1004,
            received_ts: 1005,
            bids: vec![],
            asks: vec![],
        })
        .unwrap_err();
    assert!(matches!(err, MarketError::Gap(_)));
    assert!(!book.is_valid());

    // Snapshot recovers
    book.apply_snapshot(&OrderBookSnapshot {
        instrument_id: id,
        provider_id: "binance".into(),
        sequence: 107,
        event_ts: 1006,
        received_ts: 1007,
        bids: vec![],
        asks: vec![],
    });
    assert!(book.is_valid());
}

#[test]
fn idx_entitlement_blocks_when_key_missing_and_parses_authorized_csv() {
    let secrets = Arc::new(InMemorySecretStore::default());
    let idx = IdxAdapter::new(secrets);
    assert!(!idx.has_licensed_key());

    let inst = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
    let csv = "date,open,high,low,close,volume\n2026-12-04,9900,10150,9850,10125,48210000\n";
    let bars = IdxAdapter::parse_ohlcv_csv(&inst, csv, 1_796_500_000_000).unwrap();
    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].close, Decimal::from(10125));
}

#[test]
fn rss_deduplicates_identical_articles() {
    let xml = r#"<rss><channel>
            <item><title>IDX Liquidity Update</title><link>https://example.com/1</link><description>Volume up</description></item>
            <item><title>IDX Liquidity Update</title><link>https://example.com/1</link><description>Duplicate</description></item>
        </channel></rss>"#;
    let docs = NewsSentimentFeed::parse_rss_items("PublicRSS", xml, "en", 1000);
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].published_ts, 1000);
}

#[test]
fn rss_parser_extracts_pubdate_and_deduplicates_items() {
    let xml = r#"<rss><channel>
            <item>
              <title><![CDATA[Bitcoin &amp; SOL volume surge]]></title>
              <link>https://example.com/btc-1</link>
              <pubDate>Sat, 05 Dec 2026 12:30:00 +0000</pubDate>
              <description><![CDATA[<p>Strong institutional inflow today.</p>]]></description>
            </item>
            <item>
              <title>Bitcoin &amp; SOL volume surge</title>
              <link>https://example.com/btc-1</link>
              <pubDate>Sat, 05 Dec 2026 12:30:00 +0000</pubDate>
              <description>Dup</description>
            </item>
        </channel></rss>"#;
    let docs = NewsSentimentFeed::parse_rss_items("CoinTelegraph RSS", xml, "en", 9999);
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].title, "Bitcoin & SOL volume surge");
    assert_eq!(docs[0].summary_text, "Strong institutional inflow today.");
    assert_ne!(docs[0].published_ts, 9999);
    assert_eq!(docs[0].published_ts, 1796473800000);
}

#[test]
fn reconnect_backoff_is_bounded() {
    let d0 = compute_reconnect_backoff_ms(0, 500, 30_000);
    let d5 = compute_reconnect_backoff_ms(5, 500, 30_000);
    let d20 = compute_reconnect_backoff_ms(20, 500, 30_000);
    assert!((500..1000).contains(&d0));
    assert!(d5 <= 30_000);
    assert_eq!(d20, 30_000);
}

#[test]
fn parses_yahoo_chart_fundamentals_agg_trades_and_gate_stats() {
    let y_chart = r#"{"chart":{"result":[{"timestamp":[1796346000,1796432400],"indicators":{"quote":[{"open":[6000.0,5975.0],"high":[6150.0,6100.0],"low":[5950.0,5950.0],"close":[5950.0,6100.0],"volume":[1200000,1477573]}]}}]}}"#;
    let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
    let bars =
        YahooPublicProvider::parse_chart_json(&bbca, Interval::D1, y_chart, 1_796_600_000_000)
            .unwrap();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[1].close, Decimal::from(6100));

    let y_fund = r#"{"timeseries":{"result":[{"meta":{"type":["annualTotalRevenue"]},"annualTotalRevenue":[{"asOfDate":"2025-12-31","reportedValue":{"raw":114319648000000.0}}]},{"meta":{"type":["annualOrdinarySharesNumber"]},"annualOrdinarySharesNumber":[{"asOfDate":"2025-12-31","reportedValue":{"raw":123013033200.0}}]}]}}"#;
    let (filing, facts, shares) = YahooPublicProvider::parse_fundamentals_timeseries_json(
        &bbca,
        "BBCA.JK",
        y_fund,
        1_796_600_000_000,
    )
    .unwrap();
    assert_eq!(filing.period_end, "2025-12-31");
    assert_eq!(facts.len(), 1);
    assert!(shares.unwrap() > 1e11);

    let trades_json = r#"[{"a":1,"p":"436.24","q":"1.5","T":1796540267528,"m":false},{"a":2,"p":"436.20","q":"0.5","T":1796540267529,"m":true}]"#;
    let trades = BinanceProvider::parse_agg_trades_json(trades_json).unwrap();
    assert_eq!(trades.len(), 2);
    assert!(!trades[0].is_buyer_maker);

    let gate_stats = r#"[{"time":1796538900,"open_interest":14000000.0,"mark_price":33.0,"lsr_account":2.04,"lsr_taker":0.52,"top_lsr_size":1.15},{"time":1796535300,"open_interest":13800000.0,"mark_price":32.5}]"#;
    let gate_fund = r#"[{"r":"0.0000531"}]"#;
    let snap =
        GateDerivativesProvider::parse_derivatives_json("LTC_USDT", gate_stats, gate_fund).unwrap();
    assert!(snap.oi_delta_pct.unwrap() > 1.0);
    assert!((snap.funding_rate_pct.unwrap() - 0.00531).abs() < 1e-6);
    assert!(snap.long_liq_usd.is_none());

    let partial_snap =
        GateDerivativesProvider::parse_derivatives_json("LTC_USDT", r#"[{"time":1796538900}]"#, "")
            .unwrap();
    assert!(partial_snap.latest_oi.is_none());
    assert!(partial_snap.funding_rate_pct.is_none());
    assert!(partial_snap.lsr_account.is_none());

    let ev_json = r#"{"chart":{"result":[{"events":{"dividends":{"1790000000":{"amount":50.0,"date":1790000000}},"splits":{"1780000000":{"date":1780000000,"numerator":5,"denominator":1}}}}]}}"#;
    let cas =
        YahooPublicProvider::parse_chart_events_json(&bbca, "BBCA.JK", ev_json, 1_796_600_000_000);
    assert_eq!(cas.len(), 2);
    assert_eq!(cas[0].action_type, "split");
    assert_eq!(cas[1].action_type, "dividend");
    assert_eq!(cas[1].cash_amount, Decimal::from(50));

    let no_date_fund = r#"{"timeseries":{"result":[{"meta":{"type":["annualTotalRevenue"]},"annualTotalRevenue":[{"reportedValue":{"raw":100.0}}]}]}}"#;
    assert!(YahooPublicProvider::parse_fundamentals_timeseries_json(
        &bbca,
        "BBCA.JK",
        no_date_fund,
        1_796_600_000_000
    )
    .is_err());

    let eurusd = InstrumentId::new("FX_REF", "EURUSD", AssetClass::Fx, "USD").unwrap();
    let fx_zero_vol = r#"{"chart":{"result":[{"timestamp":[1796346000],"indicators":{"quote":[{"open":[1.05412],"high":[1.05501],"low":[1.05390],"close":[1.05485],"volume":[0]}]}}]}}"#;
    let fx_bars = YahooPublicProvider::parse_chart_json(
        &eurusd,
        Interval::M5,
        fx_zero_vol,
        1_796_600_000_000,
    )
    .unwrap();
    assert_eq!(fx_bars[0].volume_kind, VolumeKind::Unavailable);
    assert_eq!(fx_bars[0].close, Decimal::from_str("1.05485").unwrap());

    let ecb_json = r#"{"rates":{"2026-12-03":{"JPY":160.1},"2026-12-04":{"JPY":160.7}}}"#;
    let usdjpy = InstrumentId::new("FX_REF", "USDJPY", AssetClass::Fx, "JPY").unwrap();
    let ecb_bars =
        FxProvider::parse_frankfurter_series(&usdjpy, ecb_json, 1_796_600_000_000).unwrap();
    assert_eq!(ecb_bars.len(), 2);
    assert_eq!(ecb_bars[1].open, ecb_bars[1].close);
    assert_eq!(ecb_bars[1].volume, Decimal::ZERO);
    assert_eq!(ecb_bars[1].volume_kind, VolumeKind::Unavailable);

    let td_json = r#"{"meta":{"symbol":"EUR/USD"},"values":[{"datetime":"2026-12-06 10:00:00","open":"1.05400","high":"1.05450","low":"1.05380","close":"1.05425"}]}"#;
    let td_bars = TwelveDataFxProvider::parse_time_series_json(
        &eurusd,
        Interval::M5,
        td_json,
        1_796_600_000_000,
    )
    .unwrap();
    assert_eq!(td_bars[0].provider_id, "twelvedata_fx");
    assert_eq!(td_bars[0].volume_kind, VolumeKind::Unavailable);
}

#[test]
fn retry_status_classification_matches_transient_errors() {
    assert!(should_retry_http_status(
        reqwest::StatusCode::TOO_MANY_REQUESTS
    ));
    assert!(should_retry_http_status(
        reqwest::StatusCode::SERVICE_UNAVAILABLE
    ));
    assert!(should_retry_http_status(
        reqwest::StatusCode::REQUEST_TIMEOUT
    ));
    assert!(!should_retry_http_status(reqwest::StatusCode::OK));
    assert!(!should_retry_http_status(reqwest::StatusCode::BAD_REQUEST));
}

#[test]
fn rate_budget_enforces_60s_sliding_window() {
    let budget = ProviderRateBudget::new(2);
    assert!(budget.try_acquire_at("binance_public", 100_000).is_ok());
    assert!(budget.try_acquire_at("binance_public", 110_000).is_ok());
    let blocked = budget.try_acquire_at("binance_public", 120_000);
    assert!(matches!(blocked, Err(MarketError::RateLimited(_))));
    assert!(budget.try_acquire_at("binance_public", 160_001).is_ok());
}

#[test]
fn readonly_key_guard_rejects_trade_and_withdraw_markers() {
    assert!(validate_readonly_provider_key("twelvedata_api_key", "td_readonly_abc123").is_ok());
    assert!(matches!(
        validate_readonly_provider_key("oanda_v20_api_key", "perm=trade:account1"),
        Err(MarketError::Unauthorized(_))
    ));
    assert!(matches!(
        validate_readonly_provider_key("idx_licensed_api_key", "key_with_withdraw_access"),
        Err(MarketError::Unauthorized(_))
    ));
}

#[test]
fn parses_gate_spot_candlesticks_trades_and_orderbook() {
    let ltc = InstrumentId::new("BINANCE", "LTCUSDT", AssetClass::Crypto, "USDT").unwrap();
    let gate_klines = r#"[["1796529600","1568025.31714","33.09","33.25","32.45","32.76","47807.241","true"],["1796544000","621243.72958","32.75","32.91","32.61","32.88","18961.457","false"]]"#;
    let bars = GateSpotProvider::parse_candlesticks_json(
        &ltc,
        Interval::H4,
        gate_klines,
        1_796_550_000_000,
    )
    .unwrap();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].provider_id, "gate_spot");
    assert_eq!(bars[1].close, Decimal::from_str("32.75").unwrap());

    let gate_trades = r#"[{"id":"26695514","create_time":"1796548522","create_time_ms":"1796548522563.775","currency_pair":"LTC_USDT","side":"sell","amount":"1.709","price":"32.89"},{"id":"26695513","create_time":"1796548518","create_time_ms":"1796548518524.104","currency_pair":"LTC_USDT","side":"buy","amount":"8.109","price":"32.90"}]"#;
    let trades = GateSpotProvider::parse_spot_trades_json(gate_trades).unwrap();
    assert_eq!(trades.len(), 2);
    assert!(trades[0].is_buyer_maker);
    assert!(!trades[1].is_buyer_maker);

    let gate_book = r#"{"current":1796548534361,"update":1796548534174,"asks":[["32.9","8.27"]],"bids":[["32.89","9.131"]]}"#;
    let book =
        GateSpotProvider::parse_spot_order_book_json(&ltc, gate_book, 1_796_548_534_500).unwrap();
    assert_eq!(book.provider_id, "gate_spot");
    assert_eq!(book.sequence, 1796548534174);
}

#[test]
fn parses_binance_catalog_ticker_and_yahoo_search_with_m30() {
    assert_eq!(Interval::M30.as_str(), "30m");
    assert_eq!(Interval::M30.duration_ms(), 1_800_000);

    let info_json = r#"{"symbols":[{"symbol":"SOLUSDT","status":"TRADING","baseAsset":"SOL","quoteAsset":"USDT","filters":[{"filterType":"PRICE_FILTER","tickSize":"0.01000000"},{"filterType":"LOT_SIZE","stepSize":"0.00100000"}]},{"symbol":"DEADCOIN","status":"BREAK","baseAsset":"DEAD","quoteAsset":"USDT","filters":[]}]}"#;
    let cat = BinanceProvider::parse_exchange_info_json(info_json).unwrap();
    assert_eq!(cat.len(), 1);
    assert_eq!(cat[0].id.symbol, "SOLUSDT");
    assert_eq!(cat[0].name, "Solana / USDT");

    let sol_id = cat[0].id.clone();
    let t_json = r#"{"lastPrice":"148.52","priceChangePercent":"4.25","bidPrice":"148.51","askPrice":"148.53","quoteVolume":"9876543.21","closeTime":1796550000000}"#;
    let quote =
        BinanceProvider::parse_ticker_24hr_json(&sol_id, t_json, 1_796_550_001_000).unwrap();
    assert_eq!(quote.price, 148.52);
    assert_eq!(quote.market_state, "LIVE");

    let y_search = r#"{"quotes":[{"symbol":"BMRI.JK","longname":"PT Bank Mandiri (Persero) Tbk","quoteType":"EQUITY","exchange":"JKT"},{"symbol":"AUDJPY=X","shortname":"AUD/JPY","quoteType":"CURRENCY"},{"symbol":"^JKSE","shortname":"Jakarta Composite Index","quoteType":"INDEX"}]}"#;
    let y_res = YahooPublicProvider::parse_search_json(y_search).unwrap();
    assert_eq!(y_res.len(), 3);
    assert_eq!(y_res[0].id.canonical_key(), "IDX:BMRI:equity:IDR");
    assert_eq!(y_res[1].id.canonical_key(), "FX_REF:AUDJPY:fx:JPY");
    assert_eq!(y_res[2].id.canonical_key(), "IDX:IHSG:index:IDR");
    assert_eq!(YahooPublicProvider::yahoo_symbol_for(&y_res[2].id), "^JKSE");
}
