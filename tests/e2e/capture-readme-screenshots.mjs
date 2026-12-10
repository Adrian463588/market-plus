import { chromium } from '../../apps/desktop/ui/node_modules/playwright-core/index.mjs';
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const uiDir = path.resolve(import.meta.dirname, '../../apps/desktop/ui');
const outDir = path.resolve(import.meta.dirname, '../../docs/assets/screenshots/desktop');
fs.mkdirSync(outDir, { recursive: true });

const viteBin = path.join(uiDir, 'node_modules/vite/bin/vite.js');
const server = spawn(process.execPath, [viteBin, 'preview', '--port', '4174', '--strictPort'], {
  cwd: uiDir,
  stdio: 'pipe',
});

async function waitForServer(url, timeoutMs = 15000) {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    try {
      const r = await fetch(url);
      if (r.ok) return;
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error('Preview server failed to start');
}

try {
  await waitForServer('http://localhost:4174');
  const executablePath = process.env.PW_CHROME_EXE || 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe';
  const browser = await chromium.launch({ headless: true, executablePath });
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  const errors = [];
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  page.on('pageerror', (e) => errors.push(e.message));
  await page.emulateMedia({ reducedMotion: 'reduce' });

  await page.addInitScript(() => {
    const startMs = 1719792000000;
    const mkBars = (sym, cls, venue, quote, base, amp, n = 160) => Array.from({ length: n }, (_, i) => {
      const c = base + Math.sin(i * 0.14) * amp + i * (amp * 0.04);
      return {
        instrument_id: { venue, symbol: sym, asset_class: cls, quote_currency: quote },
        interval: '1d',
        open_ts: startMs + i * 86400000,
        close_ts: startMs + (i + 1) * 86400000 - 1,
        open: String(c - amp * 0.06),
        high: String(c + amp * 0.14),
        low: String(c - amp * 0.14),
        close: String(c),
        volume: String(4200 + (i % 15) * 180),
        volume_kind: cls === 'fx' ? 'unavailable' : 'exchange_volume',
        provider_id: venue === 'IDX' ? 'yahoo_public' : venue === 'FX_REF' ? 'yahoo_public' : 'binance_public',
        revision: 1,
        is_final: true,
        received_ts: startMs + (i + 1) * 86400000,
      };
    });

    const barsByKey = {
      'BINANCE:BTCUSDT:crypto:USDT': mkBars('BTCUSDT', 'crypto', 'BINANCE', 'USDT', 62000, 3200),
      'IDX:BBCA:equity:IDR': mkBars('BBCA', 'equity', 'IDX', 'IDR', 8400, 260),
      'IDX:BMRI:equity:IDR': mkBars('BMRI', 'equity', 'IDX', 'IDR', 5950, 210),
      'BINANCE:SOLUSDT:crypto:USDT': mkBars('SOLUSDT', 'crypto', 'BINANCE', 'USDT', 165, 14),
      'FX_REF:USDJPY:fx:JPY': mkBars('USDJPY', 'fx', 'FX_REF', 'JPY', 151.2, 1.4),
    };

    const instruments = [
      { id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' }, name: 'Bitcoin / Tether USD', tick_size: '0.01', lot_size: '0.00001', timezone: 'UTC', sector: 'Crypto', active: true },
      { id: { venue: 'IDX', symbol: 'BBCA', asset_class: 'equity', quote_currency: 'IDR' }, name: 'Bank Central Asia Tbk', tick_size: '25', lot_size: '100', timezone: 'Asia/Jakarta', sector: 'Banking', active: true },
      { id: { venue: 'IDX', symbol: 'BMRI', asset_class: 'equity', quote_currency: 'IDR' }, name: 'Bank Mandiri (Persero) Tbk', tick_size: '25', lot_size: '100', timezone: 'Asia/Jakarta', sector: 'Banking', active: true },
      { id: { venue: 'BINANCE', symbol: 'SOLUSDT', asset_class: 'crypto', quote_currency: 'USDT' }, name: 'Solana / Tether USD', tick_size: '0.01', lot_size: '0.01', timezone: 'UTC', sector: 'Crypto', active: true },
      { id: { venue: 'FX_REF', symbol: 'USDJPY', asset_class: 'fx', quote_currency: 'JPY' }, name: 'US Dollar / Japanese Yen', tick_size: '0.001', lot_size: '1000', timezone: 'UTC', sector: 'FX', active: true },
    ];

    const quotes = {
      'BINANCE:BTCUSDT:crypto:USDT': { instrument_id: instruments[0].id, price: 68420.5, change_pct: 2.15, bid: 68419, ask: 68422, volume_24h: 184200, provider_id: 'binance_public', market_state: 'Live stream', as_of_ts: Date.now(), retrieved_ts: Date.now() },
      'IDX:BBCA:equity:IDR': { instrument_id: instruments[1].id, price: 8825, change_pct: 1.44, bid: 8800, ask: 8825, volume_24h: 92400000, provider_id: 'yahoo_public', market_state: 'Session closed (WIB)', as_of_ts: Date.now(), retrieved_ts: Date.now() },
      'IDX:BMRI:equity:IDR': { instrument_id: instruments[2].id, price: 6250, change_pct: 0.81, bid: 6225, ask: 6250, volume_24h: 71800000, provider_id: 'yahoo_public', market_state: 'Session closed (WIB)', as_of_ts: Date.now(), retrieved_ts: Date.now() },
      'BINANCE:SOLUSDT:crypto:USDT': { instrument_id: instruments[3].id, price: 184.2, change_pct: 4.35, bid: 184.1, ask: 184.3, volume_24h: 6420000, provider_id: 'binance_public', market_state: 'Live stream', as_of_ts: Date.now(), retrieved_ts: Date.now() },
      'FX_REF:USDJPY:fx:JPY': { instrument_id: instruments[4].id, price: 152.48, change_pct: -0.24, bid: null, ask: null, volume_24h: null, provider_id: 'yahoo_public', market_state: 'M5 Intraday', as_of_ts: Date.now(), retrieved_ts: Date.now() },
    };

    window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      invoke: async (cmd, args = {}) => {
        const key = args.instrumentKey || 'BINANCE:BTCUSDT:crypto:USDT';
        const sym = key.split(':')[1] || 'BTCUSDT';
        const bs = barsByKey[key] || barsByKey['BINANCE:BTCUSDT:crypto:USDT'];
        const lastClose = Number(bs[bs.length - 1].close);
        if (cmd === 'plugin:event|listen') return 1;
        if (cmd === 'list_instruments') return instruments;
        if (cmd === 'list_watchlist') return ['BINANCE:BTCUSDT:crypto:USDT', 'IDX:BBCA:equity:IDR', 'IDX:BMRI:equity:IDR'];
        if (cmd === 'get_bars' || cmd === 'refresh_bars' || cmd === 'refresh_bars_range') return bs;
        if (cmd === 'fetch_live_quote') return quotes[key] || quotes['BINANCE:BTCUSDT:crypto:USDT'];
        if (cmd === 'fetch_batch_quotes') return Object.values(quotes);
        if (cmd === 'calculate_indicators') {
          const n = bs.length;
          return {
            sma20: bs.map((b, i) => (i >= 19 ? Number(b.close) * 0.99 : null)),
            sma30: bs.map((b, i) => (i >= 29 ? Number(b.close) * 0.982 : null)),
            sma45: bs.map((b, i) => (i >= 44 ? Number(b.close) * 0.974 : null)),
            rsi14: Array.from({ length: n }, (_, i) => 48 + (i % 18)),
            bb_upper: bs.map((b, i) => (i >= 19 ? Number(b.close) * 1.03 : null)),
            bb_lower: bs.map((b, i) => (i >= 19 ? Number(b.close) * 0.96 : null)),
          };
        }
        if (cmd === 'detect_patterns') {
          const idx = bs.length - 10;
          return [[{
            name: 'Wolfe Wave Bullish',
            category: 'wolfe_wave',
            bias: 'bullish',
            detected_at_index: idx,
            confirmed_ts: Math.floor(bs[idx].close_ts / 1000),
            tolerance_pct: 1.5,
            rule_explanation: 'Causal 5-point channel touch with positive RSI divergence.',
            causal: true,
            marker_index: idx,
            signal_marker: 'BUY',
            invalidation_price: lastClose * 0.94,
            channel_points: [[idx - 40, lastClose * 0.94], [idx - 30, lastClose * 0.99], [idx - 20, lastClose * 0.95], [idx - 10, lastClose * 1.01], [idx, lastClose * 0.97]],
          }], [{ kind: 'support', level: Number((lastClose * 0.94).toFixed(2)), touches: 4 }, { kind: 'resistance', level: Number((lastClose * 1.04).toFixed(2)), touches: 3 }]];
        }
        if (cmd === 'evaluate_signal') {
          return {
            id: 'sig-270',
            instrument_id: (instruments.find((x) => `${x.id.venue}:${x.id.symbol}:${x.id.asset_class}:${x.id.quote_currency}` === key) || instruments[0]).id,
            direction: 'buy',
            score: 68,
            strategy_version: 'ma_alignment_v1@2.7.0',
            reason: `${sym} closes above rising SMA20/30/45 stack with constructive momentum.`,
            invalidation_price: String((lastClose * 0.94).toFixed(2)),
            evidence: [{ evidence_id: 'EV-TECH-270', explanation: 'Moving averages aligned ascending; RSI within neutral-bullish zone.' }],
            inputs_hash: 'h270',
            created_ts: Date.now(),
          };
        }
        if (cmd === 'screen_instruments') {
          return instruments.map((inst, i) => ({
            instrument_id: inst.id,
            last_close: quotes[`${inst.id.venue}:${inst.id.symbol}:${inst.id.asset_class}:${inst.id.quote_currency}`]?.price ?? 100,
            change_pct: [2.15, 1.44, 0.81, 4.35, -0.24][i],
            rsi14: [58.4, 54.2, 51.8, 63.1, 41.5][i],
            sma20: [67100, 8690, 6190, 178.4, 152.9][i],
            sma50: [65200, 8510, 6080, 169.1, 151.8][i],
            bullish_alignment: i !== 4,
            latest_pattern: i === 0 ? 'Wolfe Wave Bullish' : i === 3 ? 'Ascending Triangle' : null,
            provider_id: inst.id.venue === 'IDX' || inst.id.asset_class === 'fx' ? 'yahoo_public' : 'binance_public',
            as_of_ts: Date.now(),
            relative_volume: [1.42, 1.28, 1.15, 1.85, null][i],
            change_comparable: true,
          }));
        }
        if (cmd === 'get_fundamentals') {
          return [{
            ratios: {
              filing_id: 'fil-bbca-2026q3',
              period_end: '2026-09-30',
              pe_ratio: 18.4,
              pb_ratio: 4.12,
              roe_pct: 21.8,
              nim_pct: 5.65,
              npl_pct: 1.78,
              car_pct: 26.4,
              ldr_pct: 74.2,
              casa_pct: 81.5,
              net_margin_pct: 51.2,
              cash_flow_quality: 1.14,
              balance_sheet_reconciled: true,
            },
            rating: { rating: 'Strong', composite_score: 84, drivers: ['ROE 21.8% leads tier-1 peers', 'CASA ratio 81.5% keeps funding cost low', 'CAR 26.4% buffer above regulatory minimum'] },
            source_url: 'Authorized IDX Financial Statement Bundle (2026-Q3)',
          }];
        }
        if (cmd === 'get_broker_flow') {
          return {
            window_sessions: 10,
            phase_label: 'Accumulation Skew',
            bandarmology_score: 71.4,
            skew_top3: 0.342,
            skew_top5: 0.418,
            hhi_concentration: 0.164,
            foreign_net_value: 482500000000,
            disclaimer: 'Computed strictly from authorized broker-summary records (heuristic concentration proxy; not beneficial-owner identity).',
            top_buyers: [
              { broker_code: 'ZP', investor_type: 'Foreign', buy_value: 312000000000, sell_value: 64000000000, net_value: 248000000000 },
              { broker_code: 'AK', investor_type: 'Foreign', buy_value: 245000000000, sell_value: 81000000000, net_value: 164000000000 },
              { broker_code: 'YP', investor_type: 'Domestic', buy_value: 178000000000, sell_value: 92000000000, net_value: 86000000000 },
            ],
            top_sellers: [
              { broker_code: 'CC', investor_type: 'Domestic', buy_value: 52000000000, sell_value: 184000000000, net_value: -132000000000 },
              { broker_code: 'PD', investor_type: 'Domestic', buy_value: 41000000000, sell_value: 129000000000, net_value: -88000000000 },
            ],
          };
        }
        if (cmd === 'analyze_crypto_microstructure_live') {
          return {
            symbol: 'LTCUSDT',
            spot_price: 88.45,
            mark_price: 88.49,
            spot_provider: 'binance_public',
            spot_venue: 'BINANCE',
            retrieved_ts: Date.now(),
            derivatives_contract: 'LTC_USDT (Gate Perp)',
            derivatives_status: 'Gate.io Perp',
            cvd_net: 14280.5,
            cvd_bias: 'Net Buyer Aggression',
            trade_count: 500,
            spread_bps: 1.13,
            orderbook_imbalance: 0.245,
            val_price: 84.9,
            poc_price: 87.2,
            vah_price: 89.8,
            open_interest: 42850000,
            oi_delta_pct: 3.1,
            funding_rate_pct: 0.0102,
            wyckoff_phase: 'Phase D Markup',
            accumulation_zone: { low: 82.5, high: 85.4, volume_share_pct: 34.2 },
            distribution_zone: { low: 92.0, high: 95.8, volume_share_pct: 22.8 },
            setup: { direction: 'Long', entry_zone_low: 87.2, entry_zone_high: 88.6, stop_loss: 84.4, take_profit_1: 92.8, take_profit_2: 96.4, risk_reward_1: 1.85, risk_reward_2: 2.95, warnings: [] },
            disclaimer: 'Microstructure heuristic from executed aggTrades & L2 depth; not entity attribution.',
          };
        }
        if (cmd === 'analyze_forex_m5_live') {
          return {
            bars_count: 360,
            source: 'Yahoo Finance FX (=X M5)',
            retrieved_ts: Date.now(),
            setup: {
              pair: 'USD/JPY',
              timeframe: '5m',
              last_close: 152.48,
              direction: 'Short',
              confidence: 0.64,
              volume_kind: 'unavailable',
              observed_spread_pips: null,
              historical_test_spread_assumption_pips: 1.2,
              entry_price: 152.48,
              stop_loss: 152.84,
              stop_pips: 36,
              take_profit_1: 151.82,
              tp1_pips: 66,
              take_profit_2: 151.25,
              tp2_pips: 123,
              ema9: 152.53,
              rsi14: 42.1,
              adx14: 24.8,
              replay: { total_trades: 18, win_rate_pct: 61.1, net_pips: 148.5, profit_factor: 1.92 },
            },
          };
        }
        if (cmd === 'provider_statuses') {
          return [
            { id: 'binance_public', name: 'Binance Vision Spot (REST/WS)', configured: true, healthy: true, entitlement: 'Public read-only', last_latency_ms: 82, last_error: null },
            { id: 'gate_spot', name: 'Gate.io Spot & Perpetuals', configured: true, healthy: true, entitlement: 'Public read-only', last_latency_ms: 109, last_error: null },
            { id: 'yahoo_public', name: 'Yahoo Finance IDX & FX', configured: true, healthy: true, entitlement: 'Delayed public', last_latency_ms: 145, last_error: null },
            { id: 'frankfurter_ecb', name: 'Frankfurter ECB Reference', configured: true, healthy: true, entitlement: 'Daily ECB close', last_latency_ms: 64, last_error: null },
            { id: 'idx_licensed', name: 'IDX Broker Summary HTTP', configured: false, healthy: false, entitlement: 'Commercial key / CSV', last_latency_ms: null, last_error: 'No licensed key configured; authorized CSV active' },
          ];
        }
        if (cmd === 'diagnostics_snapshot') {
          return {
            migration_version: 5,
            instrument_count: instruments.length,
            bus_deduped_events: 0,
            providers: [
              { id: 'binance_public', name: 'Binance Vision Spot (REST/WS)', configured: true, healthy: true, entitlement: 'Public read-only', last_latency_ms: 82, last_error: null },
              { id: 'gate_spot', name: 'Gate.io Spot & Perpetuals', configured: true, healthy: true, entitlement: 'Public read-only', last_latency_ms: 109, last_error: null },
              { id: 'yahoo_public', name: 'Yahoo Finance IDX & FX', configured: true, healthy: true, entitlement: 'Delayed public', last_latency_ms: 145, last_error: null },
              { id: 'frankfurter_ecb', name: 'Frankfurter ECB Reference', configured: true, healthy: true, entitlement: 'Daily ECB close', last_latency_ms: 64, last_error: null },
            ],
            ollama_endpoint: 'http://127.0.0.1:11434',
            ollama_model: 'gemma4:e2b',
          };
        }
        if (cmd === 'run_forecast') {
          const h = args.horizonDays || 20;
          return {
            instrument_key: key,
            horizon_days: h,
            as_of_ts: Date.now(),
            maturity_ts: Date.now() + h * 86400000,
            spot_price: lastClose,
            q10_ret: -0.058,
            q50_ret: 0.034,
            q90_ret: 0.112,
            q10_price: Number((lastClose * Math.exp(-0.058)).toFixed(2)),
            q50_price: Number((lastClose * Math.exp(0.034)).toFixed(2)),
            q90_price: Number((lastClose * Math.exp(0.112)).toFixed(2)),
            model_name: 'M1-EWMA-StudentT',
            promoted: false,
            status_label: 'baseline, no edge detected',
            folds_evaluated: 10,
            pinball_loss_oos: 0.0184,
            baseline_m0_pinball: 0.0212,
            baseline_m1_pinball: 0.0184,
            mase: 0.94,
            coverage_80_oos: 0.812,
            ci90_improvement_low: -0.0008,
            ci90_improvement_high: 0.0042,
            pit_bins: [2, 4, 4, 2],
            calendar_id: key.startsWith('IDX:') ? 'IDX_BEI_WIB_2026_V1' : 'CRYPTO_24X7_UTC_V1',
            mae: 0.029,
            rmse: 0.038,
            directional_accuracy: 0.583,
            sample_count: 160,
            regime_label: 'Moderate Volatility Trend',
            disclaimer: 'Probabilistic quantile research only. Past performance does not indicate future returns.',
          };
        }
        if (cmd === 'run_quant_backtest') {
          return {
            simulated: true,
            strategy_id: 'sma-cross',
            strategy_name: 'SMA Cross (20/50)',
            instrument_key: key,
            profile_id: 'CRYPTO_SPOT_MAKER_TAKER_V1',
            config_hash: 'e92a7b1c40',
            data_hash: 'd8812f903a',
            engine_version: '2.7.0',
            metrics: {
              total_return_pct: 22.84,
              cagr_pct: 24.1,
              annual_vol_pct: 18.6,
              sharpe: 1.54,
              sortino: 2.18,
              calmar: 2.95,
              max_drawdown_pct: 7.72,
              max_drawdown_duration_bars: 14,
              turnover: 3.4,
              exposure_pct: 64.2,
              win_rate_pct: 58.3,
              profit_factor: 1.96,
              benchmark_return_pct: 14.5,
              alpha: 0.082,
              beta: 0.62,
              information_ratio: 0.91,
              trade_count: 12,
              rejected_fills: 0,
              annual_trading_days: 365,
            },
            equity_curve: bs.slice(0, 60).map((b, i) => ({ ts: b.close_ts, equity: 100000000 * (1 + 0.0035 * i + Math.sin(i * 0.25) * 0.015), drawdown_pct: Math.max(0, Math.sin(i * 0.3) * 4.5) })),
            trades: [],
            rejected_reasons: [],
            manifest: { manifest_id: 'man-270', strategy_id: 'sma-cross', strategy_version: '2.7.0', config_hash: 'e92a7b1c40', data_hash: 'd8812f903a', calendar_id: 'CRYPTO_24X7_UTC_V1', engine_version: '2.7.0', seed: 42, fee_bps: 10, slippage_bps: 5, spread_bps: 4, sample_bars: 160, universe: key },
            cost_breakdown: { gross_pnl: 25120000, total_fees: 1480000, total_slippage: 540000, total_spread_cost: 260000, net_pnl: 22840000, expectancy: 1903333, ledger_reconciled: true, ledger_diff: 0 },
            disclaimer: 'Historical test on recorded bars; zero live order execution.',
          };
        }
        if (cmd === 'journal_track_record') {
          return { total_logged: 12, evaluated_count: 9, open_count: 3, wins: 6, losses: 3, expired_count: 0, no_trade_count: 1, hit_rate_pct: 66.7, expectancy_r: 0.58 };
        }
        if (cmd === 'list_recommendations') {
          const now = Date.now();
          return [
            {
              entry: {
                id: 'r1', signal_id: 'sig-270', instrument_id: instruments[0].id, interval: '1d',
                provider_id: 'binance_public', venue: 'BINANCE', rule_version: 'ma_alignment_v1@2.7.0',
                direction: 'buy', score: 68, entry_low: 64200, entry_high: 65100, stop_loss: 61800,
                tp1: 69400, tp2: 72500, horizon: 'swing', issued_as_of_ts: now - 86400000 * 6,
                retrieved_ts: now, freshness_state: 'live', rationale: 'Bullish MA20/30/45 stack with RSI 58.4',
              },
              eval: {
                rec_id: 'r1', status: 'tp1_hit', same_candle_ambiguous: false, realized_r: 1.82,
                evaluated_price: 69500, evaluated_bar_ts: now - 86400000, evaluated_at_ts: now, rule_note: 'TP1 crossed cleanly',
              },
            },
            {
              entry: {
                id: 'r2', signal_id: 'sig-271', instrument_id: instruments[1].id, interval: '1d',
                provider_id: 'yahoo_public', venue: 'IDX', rule_version: 'ma_alignment_v1@2.7.0',
                direction: 'buy', score: 72, entry_low: 8550, entry_high: 8700, stop_loss: 8300,
                tp1: 9150, tp2: 9500, horizon: 'swing', issued_as_of_ts: now - 86400000 * 3,
                retrieved_ts: now, freshness_state: 'delayed', rationale: 'BBCA closes above SMA20 support',
              },
              eval: {
                rec_id: 'r2', status: 'open', same_candle_ambiguous: false, realized_r: null,
                evaluated_price: null, evaluated_bar_ts: null, evaluated_at_ts: now, rule_note: 'Awaiting target or stop',
              },
            },
          ];
        }
        if (cmd === 'ollama_health') {
          return { reachable: false, endpoint: 'http://127.0.0.1:11434', configured_model: 'gemma4:e2b', available_models: [], model_ready: false, guidance: 'Start local Ollama for narrative synthesis' };
        }
        if (cmd === 'run_ai_analysts') {
          return {
            instrument_key: key,
            as_of_iso: new Date().toISOString(),
            model_used: 'deterministic',
            offline_fallback: true,
            roles: [
              { role: 'Technical', summary: `${sym} trades above SMA20/30/45 stack with RSI 58.4.`, cited_fact_ids: ['EV-TECH-270'], status: 'ok', warnings: [] },
              { role: 'NewsSentiment', summary: 'Headline sentiment balanced; no negative catalysts flagged.', cited_fact_ids: ['EV-NEWS-270'], status: 'ok', warnings: [] },
              { role: 'Risk', summary: 'Invalidation defined below 6% swing support buffer.', cited_fact_ids: ['EV-RISK-270'], status: 'ok', warnings: [] },
            ],
            synthesis: `Deterministic FactBundle synthesis for ${sym}: trend metrics remain positive with invalidation intact.`,
            cited_fact_ids: ['EV-TECH-270', 'EV-NEWS-270', 'EV-RISK-270'],
            disclaimer: 'AI analyst output restates deterministic facts only; not OJK-licensed advice.',
          };
        }
        if (cmd === 'run_backtest') {
          const metrics = (ret, sharpe, wr, dd, trades) => ({
            total_return_pct: ret,
            cagr_pct: ret * 1.1,
            annual_vol_pct: 16.4,
            sharpe,
            sortino: sharpe * 1.35,
            max_drawdown_pct: dd,
            win_rate_pct: wr,
            profit_factor: 1.88,
            expectancy: 0.42,
            exposure_pct: 61.5,
            turnover: 2.8,
            trade_count: trades,
            benchmark_buy_hold_pct: 12.6,
            sharpe_ci95_low: sharpe - 0.35,
            sharpe_ci95_high: sharpe + 0.35,
          });
          return {
            simulated: true,
            strategy_id: 'ma_alignment_v1',
            strategy_version: 'ma_alignment_v1@2.7.0',
            dataset_hash: 'd8812f903a',
            seed: 42,
            in_sample: metrics(24.2, 1.62, 60.0, 5.4, 20),
            out_of_sample: metrics(19.4, 1.48, 57.1, 6.8, 14),
            equity_curve: bs.slice(0, 60).map((b, i) => ({ ts: b.close_ts, equity: 100000000 * (1 + 0.003 * i + Math.sin(i * 0.2) * 0.012), drawdown_pct: Math.max(0, Math.sin(i * 0.3) * 4.1) })),
            trades: [],
            assumptions: '70/30 chronological walk-forward split with 15 bps round-trip fees and close-to-next-open execution.',
            markdown_report: '# Historical Test Report',
          };
        }
        if (cmd === 'score_matured_forecasts') {
          return [{
            forecast: {
              id: 'fc-prior-270',
              instrument_key: key,
              horizon_days: 7,
              model_name: 'M1-EWMA-StudentT',
              promoted: false,
              status_label: 'baseline, no edge detected',
              as_of_ts: Date.now() - 86400000 * 10,
              maturity_ts: Date.now() - 86400000 * 3,
              spot_price: Number((lastClose * 0.96).toFixed(2)),
              q10_ret: -0.041,
              q50_ret: 0.018,
              q90_ret: 0.072,
              q10_price: Number((lastClose * 0.92).toFixed(2)),
              q50_price: Number((lastClose * 0.98).toFixed(2)),
              q90_price: Number((lastClose * 1.03).toFixed(2)),
              pinball_loss_oos: 0.0172,
              coverage_80_oos: 0.82,
              created_at_ts: Date.now() - 86400000 * 10,
            },
            evaluation: {
              forecast_id: 'fc-prior-270',
              realized_price: lastClose,
              realized_log_ret: 0.0408,
              in_80_band: true,
              pinball_q10: 0.0082,
              pinball_q50: 0.0114,
              pinball_q90: 0.0031,
              scored_at_ts: Date.now() - 86400000,
            },
          }];
        }
        if (cmd === 'idx_market_status') {
          return { wib_time: '15:10 WIB', session_state: 'Closed (After-Hours)', is_open: false };
        }
        if (cmd === 'list_drawings' || cmd === 'list_manual_positions' || cmd === 'list_news_sentiment' || cmd === 'search_instruments' || cmd === 'list_alert_rules' || cmd === 'list_workspace_layouts' || cmd === 'get_fear_and_greed' || cmd === 'evaluate_alerts') return [];
        return null;
      },
    };
  });

  await page.goto('http://localhost:4174', { waitUntil: 'networkidle' });
  await page.locator('canvas').first().waitFor();
  await page.waitForTimeout(400);
  await page.screenshot({ path: path.join(outDir, '02-chart.png') });

  // 01 Terminal + run 20D Forecast + AI Consensus so screenshot shows rich Sprint 2 Bento cards
  await page.getByRole('button', { name: 'Terminal' }).click();
  await page.getByRole('button', { name: '20D', exact: true }).click();
  await page.getByRole('button', { name: 'Run 20D Forecast' }).click();
  await page.getByRole('button', { name: 'Run Multi-Role Analysts' }).click();
  await page.waitForTimeout(350);
  await page.evaluate(() => {
    window.scrollTo(0, 0);
    document.querySelectorAll('.mp-main, .mp-shell, main').forEach((el) => { el.scrollTop = 0; });
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  });
  await page.mouse.move(0, 0);
  await page.waitForTimeout(200);
  await page.screenshot({ path: path.join(outDir, '01-terminal.png') });

  // 03 Markets (Light + Dark)
  await page.getByRole('button', { name: 'Markets' }).click();
  await page.waitForTimeout(300);
  await page.screenshot({ path: path.join(outDir, '03-markets.png') });
  await page.getByRole('button', { name: 'Dark' }).click();
  await page.waitForTimeout(250);
  await page.screenshot({ path: path.join(outDir, '03b-markets-dark.png') });
  await page.getByRole('button', { name: 'Light' }).click();
  await page.waitForTimeout(200);

  // 04 Screener
  await page.getByRole('button', { name: 'Screener' }).click();
  await page.getByRole('button', { name: 'Run Screener' }).click();
  await page.waitForTimeout(350);
  await page.screenshot({ path: path.join(outDir, '04-screener.png') });

  // 05 Fundamentals (switch to BBCA.JK so IDX banking ratios render)
  await page.locator('.mp-leftnav').getByRole('button', { name: /BBCA/ }).first().click();
  await page.waitForTimeout(250);
  await page.getByRole('button', { name: 'Fundamentals' }).click();
  await page.waitForTimeout(350);
  await page.screenshot({ path: path.join(outDir, '05-fundamentals.png') });

  // 06 IDX Flow
  await page.getByRole('button', { name: 'IDX Flow' }).click();
  await page.waitForTimeout(350);
  await page.screenshot({ path: path.join(outDir, '06-idx-flow.png') });

  // 07 Crypto & FX
  await page.getByRole('button', { name: 'Crypto & FX' }).click();
  await page.getByRole('button', { name: 'Analyze LTCUSDT' }).click();
  await page.getByRole('button', { name: 'Run USDJPY M5' }).click();
  await page.waitForTimeout(350);
  await page.screenshot({ path: path.join(outDir, '07-crypto-fx.png') });

  // 08 Settings
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.waitForTimeout(300);
  await page.screenshot({ path: path.join(outDir, '08-settings.png') });

  // 09 More / Labs (Historical Test + Journal)
  await page.getByRole('button', { name: /More \/ Labs/i }).click();
  await page.getByRole('button', { name: 'Historical Test' }).click();
  await page.getByRole('button', { name: 'Run Historical Test' }).click();
  await page.waitForTimeout(350);
  await page.screenshot({ path: path.join(outDir, '09-more-labs.png') });

  await page.getByRole('button', { name: 'Journal' }).click();
  await page.waitForTimeout(300);
  await page.screenshot({ path: path.join(outDir, '09b-journal.png') });

  if (errors.length > 0) {
    throw new Error(`Screenshot capture console/page errors: ${JSON.stringify(errors)}`);
  }
  console.log('Captured all 11 Desktop screenshots into', outDir);
  await browser.close();
} finally {
  server.kill();
}
