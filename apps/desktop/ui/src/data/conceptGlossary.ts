import type { Locale } from '../i18n';

export type ConceptKey =
  | 'candlestick'
  | 'ema_sma'
  | 'rsi'
  | 'macd'
  | 'vwap'
  | 'cvd'
  | 'l2_depth'
  | 'imbalance'
  | 'broker_summary'
  | 'market_maker'
  | 'walk_forward'
  | 'sentiment'
  | 'sqlite_wal'
  | 'ws_reconnect';

export interface ConceptEntry {
  key: ConceptKey;
  title: string;
  simple: string;
  technical: string;
  limitation: string;
  codeRef: string;
}

const EN_GLOSSARY: Record<ConceptKey, ConceptEntry> = {
  candlestick: {
    key: 'candlestick',
    title: 'Candlestick (OHLCV)',
    simple:
      'One candle summarizes price movement during a single time window. The thick body shows the opening and closing prices, while the thin wicks mark the highest and lowest prices traded.',
    technical:
      'Each bar stores Open, High, Low, Close, and Volume indexed by canonical key (venue:symbol:asset_class:quote) with UTC open_ts and close_ts epoch milliseconds, plus VolumeKind (ExchangeVolume, TickVolume, or Unavailable).',
    limitation:
      'Candles hide the exact trade sequence inside the interval and cannot show liquidity resting away from executed trades.',
    codeRef: 'crates/domain/src/lib.rs · Bar',
  },
  ema_sma: {
    key: 'ema_sma',
    title: 'SMA and EMA',
    simple:
      'A Simple Moving Average takes the equal average of recent closing prices to smooth noise. An Exponential Moving Average gives more weight to the newest bars so it reacts sooner to turning prices.',
    technical:
      'SMA(n) = sum(close[i-n+1..=i]) / n. EMA(n) uses smoothing factor alpha = 2 / (n + 1), seeded with SMA(n) at index n-1 and updated as alpha * close[i] + (1 - alpha) * prev. Warm-up indices before n-1 return null.',
    limitation:
      'Both averages lag price reversals and generate repeated whipsaws during sideways range-bound sessions.',
    codeRef: 'crates/indicators/src/lib.rs · sma, ema',
  },
  rsi: {
    key: 'rsi',
    title: 'Relative Strength Index (RSI)',
    simple:
      'RSI compares the size of recent upward closes against recent downward closes on a 0 to 100 scale. Readings near 70 often appear after sustained rallies, while readings near 30 follow sharp drops.',
    technical:
      'Uses Wilder smoothing after an initial n-bar average: avg_gain_t = (avg_gain_{t-1} * (n - 1) + gain_t) / n, RS = avg_gain / avg_loss, and RSI = 100 - 100 / (1 + RS). Flat periods (|avg_gain| <= 1e-15 and |avg_loss| <= 1e-15) return 50.0; zero average loss returns 100.0.',
    limitation:
      'Overbought or oversold thresholds can stay pinned during strong trends and never guarantee an immediate reversal.',
    codeRef: 'crates/indicators/src/lib.rs · rsi',
  },
  macd: {
    key: 'macd',
    title: 'MACD (12, 26, 9)',
    simple:
      'MACD tracks the distance between a faster 12-bar trend average and a slower 26-bar average. When the gap crosses its 9-bar signal line, momentum may be accelerating or fading.',
    technical:
      'MACD line = EMA(12) - EMA(26) over close prices. Signal line = EMA(9) computed over defined MACD values; Histogram = MACD line - Signal line. Warm-up indices emit null.',
    limitation:
      'Because MACD is built from moving averages, signals arrive after a move has already started and weaken in choppy ranges.',
    codeRef: 'crates/indicators/src/lib.rs · macd',
  },
  vwap: {
    key: 'vwap',
    title: 'Session VWAP',
    simple:
      'Session VWAP is the average price paid per traded unit since the start of the UTC trading day. High-volume trades shift this benchmark much more than quiet trades.',
    technical:
      'Resets whenever open_ts.div_euclid(86_400_000) changes. Accumulates typical_price * volume where typical_price = (high + low + close) / 3, returning cum_pv / cum_v when cumulative volume > 1e-12.',
    limitation:
      'FX reference feeds with VolumeKind::Unavailable have zero exchange volume, making session VWAP unavailable for those series.',
    codeRef: 'crates/indicators/src/lib.rs · session_vwap',
  },
  cvd: {
    key: 'cvd',
    title: 'Cumulative Volume Delta (CVD)',
    simple:
      'CVD adds up aggressive market buys minus aggressive market sells over recent executed trades. Rising CVD alongside flat or falling price can hint at passive demand.',
    technical:
      'From exchange aggTrades, buyer-initiated taker volume (is_buyer_maker == false) adds +qty and seller-initiated volume (is_buyer_maker == true) adds -qty across the window: CVD = sum(signed_qty).',
    limitation:
      'Covers only the selected public spot venue window and cannot distinguish genuine conviction from hedged or arbitrage executions.',
    codeRef: 'crates/flow/src/lib.rs · compute_trade_cvd',
  },
  l2_depth: {
    key: 'l2_depth',
    title: 'Level 2 Market Depth',
    simple:
      'Level 2 depth lists the limit buy bids below market price and limit sell asks above it at each price tier. Thick tiers show where resting liquidity sits right now.',
    technical:
      'OrderBookReconstructor applies a full snapshot first, then strictly contiguous sequence deltas (first_sequence <= last + 1). Any sequence gap marks the book invalid and forces a fresh snapshot.',
    limitation:
      'Resting limit orders can be cancelled in milliseconds before price reaches them, so displayed depth is temporary.',
    codeRef: 'crates/market-data/src/events.rs · OrderBookReconstructor',
  },
  imbalance: {
    key: 'imbalance',
    title: 'Order-Book Imbalance',
    simple:
      'Order-book imbalance measures whether there is more visible buying size on the bids or selling size on the asks near the current spread.',
    technical:
      'Computed on top book levels as (bid_depth - ask_depth) / (bid_depth + ask_depth), yielding a bounded score in [-1, +1].',
    limitation:
      'Short-lived quote skews happen often in automated markets and do not reliably predict multi-hour direction.',
    codeRef: 'crates/flow/src/lib.rs · compute_order_book_metrics',
  },
  broker_summary: {
    key: 'broker_summary',
    title: 'IDX Broker Summary & Concentration',
    simple:
      'IDX broker summary ranks which brokerage firms bought or sold the most rupiah value on a stock during the day or multi-day window, and how concentrated top buyers are.',
    technical:
      'Net value per broker = buy_value - sell_value. Concentration uses HHI = sum((buy_value_i / gross_buy_sum)^2). Top-N skew = (top_N_net_buy - top_N_net_sell) / denom. Composite bandarmology score weights 0.75 * skew_top3 + 0.25 * foreign_flow_norm scaled by 100.',
    limitation:
      'Each IDX broker code aggregates orders from many retail and institutional accounts. Broker codes cannot prove beneficial ownership or coordinated intent, and live API access requires licensed IDX credentials.',
    codeRef: 'crates/flow/src/lib.rs · analyze_broker_flow',
  },
  market_maker: {
    key: 'market_maker',
    title: 'Market-Maker Activity Proxies',
    simple:
      'Instead of guessing hidden identities, Market Plus combines public order-book depth, executed trade delta, perpetual funding, open interest changes, or imported IDX broker flow into descriptive flow metrics.',
    technical:
      'Missing fields (such as long/short liquidations or spread on public feeds) remain Option::None rather than zero defaults. Outputs label observable liquidity regimes such as Accumulation or Markup without claiming beneficial owner identity.',
    limitation:
      'All microstructure metrics describe observed venue activity in one feed window and never prove hidden operator intent or guarantee price follow-through.',
    codeRef: 'crates/market-data/src/crypto.rs · DerivativesSnapshot',
  },
  walk_forward: {
    key: 'walk_forward',
    title: 'Walk-Forward Historical Testing',
    simple:
      'Walk-forward testing evaluates strategy rules on earlier historical bars first, skips a short buffer window, and measures how the exact same rules behaved on later unseen bars after trading costs.',
    technical:
      'Signals computed on closed bar t enter at bar t+1 open (no lookahead). Splits data chronologically into in-sample (~70%) and out-of-sample after an embargo (default 5 bars), charging fee_bps (15) + slippage_bps (10), IDX tick/lot normalization, and block-bootstrap 95% Sharpe intervals.',
    limitation:
      'Historical backtests reflect past volatility, fees, and assumptions only; past backtest metrics do not guarantee future trading results.',
    codeRef: 'crates/backtest/src/lib.rs · run_walk_forward_backtest',
  },
  sentiment: {
    key: 'sentiment',
    title: 'News Sentiment & Evidence Abstention',
    simple:
      'Market Plus pulls headlines from public RSS feeds and crypto Fear & Greed indices, indexes them locally, and withholds summaries whenever no real headlines exist for a symbol.',
    technical:
      'NewsSentimentFeed parses RSS items, deduplicates by SHA-256 of normalized title+link, stores documents in SQLite FTS5, and sanitizes untrusted text against prompt injection. Local AI (Ollama) is restricted to cited evidence IDs and numeric claims matching retrieved records.',
    limitation:
      'Yahoo Finance RSS often returns 0 headlines for `.JK` tickers (such as BBCA.JK); Market Plus reports abstention rather than inventing text.',
    codeRef: 'crates/market-data/src/news.rs · crates/retrieval/src/lib.rs',
  },
  sqlite_wal: {
    key: 'sqlite_wal',
    title: 'SQLite WAL Persistence',
    simple:
      'SQLite Write-Ahead Logging saves your bars, drawings, and recommendation logs safely on disk so reads and background updates do not corrupt data if the app closes.',
    technical:
      'PRAGMA journal_mode=WAL appends new pages to market_plus.db-wal before checkpointing to the main database file. Forward schema migrations (0001..0004) enforce foreign keys and append-only triggers on recommendation_log.',
    limitation:
      'Encrypted sync bundles exclude OS Keyring / Android Keystore secrets by design.',
    codeRef: 'crates/storage/src/lib.rs · migrations/0004_recommendation_journal.sql',
  },
  ws_reconnect: {
    key: 'ws_reconnect',
    title: 'WebSocket Reconnect & Gap Backfill',
    simple:
      'When live crypto streaming drops due to Wi-Fi changes or exchange disconnects, Market Plus waits briefly before reconnecting and checks whether any candles were missed.',
    technical:
      'compute_reconnect_backoff_ms applies bounded exponential backoff with deterministic jitter. detect_kline_gap checks consecutive open_ts differences against interval duration and triggers REST backfill on gaps.',
    limitation:
      'ISP DNS filtering can still block primary endpoints; Market Plus falls back to Gate.io Spot with explicit provider attribution when needed.',
    codeRef: 'crates/market-data/src/events.rs · compute_reconnect_backoff_ms',
  },
};

const ID_GLOSSARY: Partial<Record<ConceptKey, ConceptEntry>> = {
  rsi: {
    ...EN_GLOSSARY.rsi,
    title: 'Relative Strength Index (RSI)',
    simple:
      'RSI membandingkan besarnya kenaikan penutupan terhadap penurunan penutupan pada skala 0 sampai 100. Angka di atas 70 sering muncul saat reli panjang, sedangkan di bawah 30 muncul setelah penurunan tajam.',
    technical:
      'Menggunakan perataan Wilder: avg_gain_t = (avg_gain_{t-1} * (n - 1) + gain_t) / n, RS = avg_gain / avg_loss, dan RSI = 100 - 100 / (1 + RS). Pasar datar mengembalikan 50.0; rata-rata rugi nol mengembalikan 100.0.',
    limitation:
      'Angka jenuh beli atau jenuh jual bisa bertahan lama pada tren kuat dan tidak menjamin pembalikan arah.',
  },
  broker_summary: {
    ...EN_GLOSSARY.broker_summary,
    title: 'Ringkasan Broker IDX & Konsentrasi',
    simple:
      'Ringkasan broker IDX mengurutkan sekuritas dengan nilai beli atau jual bersih terbesar pada suatu saham, serta mengukur seberapa terkonsentrasi pembeli teratasnya.',
    technical:
      'Nilai bersih = buy_value - sell_value. Konsentrasi HHI = sum((buy_value_i / gross_buy_sum)^2). Skor gabungan memberi bobot 0.75 * skew_top3 + 0.25 * foreign_flow_norm dalam skala -100 hingga +100.',
    limitation:
      'Satu kode broker menggabungkan pesanan banyak nasabah ritel dan institusi. Data ini tidak membuktikan pemilik manfaat ataupun niat pelaku pasar, dan akses API langsung memerlukan kunci berlisensi.',
  },
  walk_forward: {
    ...EN_GLOSSARY.walk_forward,
    title: 'Uji Historis Walk-Forward',
    simple:
      'Uji walk-forward mengevaluasi aturan strategi pada data historis awal, memberi jeda embargo singkat, lalu menguji aturan yang sama pada data berikutnya setelah memperhitungkan biaya transaksi.',
    technical:
      'Sinyal dihitung pada penutupan bar t dan masuk di pembukaan bar t+1 (tanpa lookahead), memakai pemisahan kronologis ~70% in-sample, embargo 5 bar, komisi 15 bps, slippage 10 bps, aturan lot/fraksi IDX, dan interval kepercayaan Sharpe 95%.',
    limitation:
      'Hasil uji historis mencerminkan data masa lalu dengan asumsi biaya tertentu dan tidak menjamin kinerja di masa depan.',
  },
};

export function getConceptEntry(key: ConceptKey, locale: Locale): ConceptEntry {
  if (locale === 'id' && ID_GLOSSARY[key]) {
    return ID_GLOSSARY[key] as ConceptEntry;
  }
  return EN_GLOSSARY[key];
}
