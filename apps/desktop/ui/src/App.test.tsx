import { act, render, screen, fireEvent, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import '@testing-library/jest-dom/vitest';
import App from './App';
import { api } from './ipc';

describe('Market Plus Desktop UI', () => {
  it('opens Markets with the flat IDX calendar response used by the native app', async () => {
    vi.stubGlobal('__TAURI_INTERNALS__', { invoke: vi.fn(async (command: string) => {
      if (command === 'idx_market_status') {
        return { wib_date: '2026-12-06', wib_time: '20:30', timezone: 'Asia/Jakarta', is_trading_day: false, session_state: 'closed', holiday_name: null };
      }
      if (command === 'diagnostics_snapshot' || command === 'ollama_health' || command === 'journal_track_record') return null;
      return [];
    }) });
    const view = render(<App />);
    try {
      fireEvent.click(screen.getByRole('button', { name: 'Markets' }));
      expect(await screen.findByText(/IDX \(2026-12-06 20:30\): closed/)).toBeInTheDocument();
    } finally {
      view.unmount();
      vi.unstubAllGlobals();
    }
  });

  it('clears previous symbols when the next provider search fails', async () => {
    vi.stubGlobal('__TAURI_INTERNALS__', { invoke: vi.fn().mockRejectedValue(new Error('offline')) });
    const searchInstruments = vi.spyOn(api, 'searchInstruments').mockImplementation(async (query) => {
      if (query !== 'SOL') throw new Error('Provider offline');
      return [{
        id: { venue: 'BINANCE', symbol: 'SOLUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
        name: 'Solana', tick_size: '0.01', lot_size: '0.001', timezone: 'UTC', sector: null, active: true,
      }];
    });
    const view = render(<App />);
    try {
      const input = screen.getByRole('textbox', { name: 'Search any symbol' });
      fireEvent.change(input, { target: { value: 'SOL' } });
      expect(await screen.findByRole('button', { name: /SOLUSDT Solana/ })).toBeInTheDocument();
      fireEvent.change(input, { target: { value: 'ZZZZ' } });
      await waitFor(() => expect(searchInstruments).toHaveBeenCalledWith('ZZZZ', undefined));
      expect(screen.queryByRole('button', { name: /SOLUSDT Solana/ })).not.toBeInTheDocument();
    } finally {
      view.unmount();
      searchInstruments.mockRestore();
      vi.unstubAllGlobals();
    }
  });

  it('filters a screener snapshot by asset class and keeps the source visible', async () => {
    const screenInstruments = vi.spyOn(api, 'screenInstruments').mockResolvedValue([
      {
        instrument_id: { venue: 'IDX', symbol: 'BBCA', asset_class: 'equity', quote_currency: 'IDR' },
        last_close: 8700, change_pct: 0.2, rsi14: 55, sma20: 8500, sma50: 8200,
        bullish_alignment: true, latest_pattern: null, relative_volume: 1.3, provider_id: 'yahoo_public',
      },
      {
        instrument_id: { venue: 'BINANCE', symbol: 'SOLUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
        last_close: 125, change_pct: -0.4, rsi14: 48, sma20: 121, sma50: 119,
        bullish_alignment: false, latest_pattern: null, relative_volume: 2.1, provider_id: 'binance_public',
      },
    ]);
    try {
      render(<App />);
      fireEvent.click(screen.getByRole('button', { name: 'Screener' }));
      fireEvent.click(screen.getByRole('button', { name: 'Run Screener' }));
      expect(await screen.findByText('binance_public')).toBeInTheDocument();
      fireEvent.change(screen.getByLabelText('Market'), { target: { value: 'equity' } });
      expect(screen.queryByText('binance_public')).not.toBeInTheDocument();
      expect(screen.getByText('yahoo_public')).toBeInTheDocument();
    } finally {
      screenInstruments.mockRestore();
    }
  });

  it('renders workstation navigation, analysis badge, and language/theme toggles', async () => {
    const view = render(<App />);
    try {
      await waitFor(() => expect(screen.getByText('Market Plus')).toBeInTheDocument());
      expect(screen.getByText('Analysis Only')).toBeInTheDocument();
      expect(screen.getByText('Signal Inspector')).toBeInTheDocument();

      const langBtn = screen.getByRole('button', { name: 'EN' });
      fireEvent.click(langBtn);
      expect(screen.getByRole('button', { name: 'ID' })).toBeInTheDocument();
      expect(screen.getByText('Inspektur Sinyal')).toBeInTheDocument();
    } finally {
      view.unmount();
    }
  });

  it('opens keyboard shortcuts modal and enforces single primary button per tab', async () => {
    const view = render(<App />);
    try {
      await waitFor(() => expect(screen.getByText('Market Plus')).toBeInTheDocument());
      fireEvent.click(screen.getByRole('button', { name: /Shortcuts/i }));
      expect(screen.getByRole('dialog', { name: 'Keyboard Shortcuts' })).toBeInTheDocument();
      fireEvent.click(screen.getByRole('button', { name: 'Close' }));
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();

      fireEvent.click(screen.getByRole('button', { name: 'Screener' }));
      expect(screen.getByText(/Price & Signal Alerts/i)).toBeInTheDocument();

      fireEvent.click(screen.getByRole('button', { name: /More \/ Labs/i }));
      fireEvent.click(screen.getByRole('button', { name: 'Historical Test' }));
      const runBtn = screen.getByRole('button', { name: 'Run Historical Test' });
      const explainBtn = screen.getByRole('button', { name: 'Explain Signal' });
      expect(runBtn.className).toContain('mp-btn-primary');
      expect(explainBtn.className).not.toContain('mp-btn-primary');
      expect(screen.queryByText(/Paper Trading Only/i)).not.toBeInTheDocument();

      fireEvent.click(screen.getByRole('button', { name: 'Journal' }));
      expect(screen.getByText(/Recommendation Journal/i)).toBeInTheDocument();

      fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
      expect(screen.getByText(/labs\.paperTrading/i)).toBeInTheDocument();
    } finally {
      view.unmount();
    }
  });

  it('surfaces plain retryable error state with expandable technical details', async () => {
    render(<App />);
    fireEvent.click(screen.getByRole('button', { name: 'Refresh Prices' }));
    await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
    expect(screen.getByRole('button', { name: 'Retry' })).toBeInTheDocument();
    expect(screen.getByText('Technical details')).toBeInTheDocument();
  });

  it('renders chart-first terminal with 30m timeframe, MA20/30/45+Stoch indicators, 10 drawing tools, and collapsible inspector', async () => {
    const view = render(<App />);
    try {
      await waitFor(() => expect(screen.getByRole('button', { name: '30m' })).toBeInTheDocument());
      expect(screen.getByRole('button', { name: '6M' })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Trendline' })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Parallel Channel' })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Price Measure' })).toBeInTheDocument();

      fireEvent.click(screen.getByRole('button', { name: 'Indicators' }));
      expect(screen.getByRole('button', { name: 'MA20' })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'MA30' })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'MA45' })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Stoch(14,3)' })).toBeInTheDocument();

      const toggleBtn = screen.getByRole('button', { name: 'Hide Inspector' });
      fireEvent.click(toggleBtn);
      expect(screen.getByRole('button', { name: 'Inspector' })).toBeInTheDocument();
    } finally {
      view.unmount();
    }
  });

  it('starts live kline stream for Binance crypto and ignores mismatched symbols', async () => {
    const startSpy = vi.spyOn(api, 'startCryptoStream').mockResolvedValue('crypto-kline-stream');
    const stopSpy = vi.spyOn(api, 'stopCryptoStream').mockResolvedValue(true);
    let callbackId = 1;
    const listeners: Record<string, (ev: unknown) => void> = {};
    vi.stubGlobal('__TAURI_EVENT_PLUGIN_INTERNALS__', {
      unregisterListener: vi.fn(),
    });
    vi.stubGlobal('__TAURI_INTERNALS__', {
      invoke: vi.fn(async (command: string, payload?: { event?: string; handler?: number }) => {
        if (command === 'plugin:event|listen' && payload?.event) {
          return callbackId++;
        }
        if (command === 'list_instruments') {
          return [
            {
              id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
              name: 'Bitcoin',
              tick_size: '0.01',
              lot_size: '0.00001',
              timezone: 'UTC',
              sector: 'Crypto',
              active: true,
            },
          ];
        }
        if (command === 'fetch_live_quote' || command === 'evaluate_signal') {
          return null;
        }
        if (command === 'idx_market_status') {
          return { wib_date: '2026-12-06', wib_time: '21:55', timezone: 'Asia/Jakarta', is_trading_day: false, session_state: 'closed', holiday_name: null };
        }
        if (command === 'diagnostics_snapshot' || command === 'ollama_health' || command === 'journal_track_record') return null;
        return [];
      }),
      transformCallback: vi.fn((cb: (ev: unknown) => void) => {
        listeners.latest = cb;
        return 1;
      }),
    });
    const view = render(<App />);
    try {
      await waitFor(() => expect(startSpy).toHaveBeenCalledWith('BINANCE:BTCUSDT:crypto:USDT', '1d'));
      await waitFor(() => expect(listeners.latest).toBeDefined());
      fireEvent.click(screen.getByRole('button', { name: 'Markets' }));
      await act(async () => {
        listeners.latest({
          payload: {
            instrument_key: 'BINANCE:ETHUSDT:crypto:USDT',
            interval: '1d',
            stream_state: 'live_stream',
            event_ts: 1700000040000,
            bar: {
              instrument_id: { venue: 'BINANCE', symbol: 'ETHUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
              interval: '1d',
              open_ts: 1700000000000,
              close_ts: 1700086399999,
              open: '3100',
              high: '3150',
              low: '3090',
              close: '3125',
              volume: '50',
              volume_kind: 'exchange_volume',
              provider_id: 'binance_public',
              revision: 1,
              is_final: false,
              received_ts: 1700000040001,
            },
          },
        });
      });
      expect(screen.queryByText('Live stream')).not.toBeInTheDocument();

      await act(async () => {
        listeners.latest({
          payload: {
            instrument_key: 'BINANCE:BTCUSDT:crypto:USDT',
            interval: '1d',
            stream_state: 'live_stream',
            event_ts: 1700000040000,
            bar: {
              instrument_id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
              interval: '1d',
              open_ts: 1700000000000,
              close_ts: 1700086399999,
              open: '99100',
              high: '99500',
              low: '99000',
              close: '99420',
              volume: '120',
              volume_kind: 'exchange_volume',
              provider_id: 'binance_public',
              revision: 1,
              is_final: false,
              received_ts: 1700000040001,
            },
          },
        });
      });
      expect(await screen.findByText('Live stream')).toBeInTheDocument();
      expect((await screen.findAllByText('99,420')).length).toBeGreaterThan(0);
    } finally {
      view.unmount();
      startSpy.mockRestore();
      stopSpy.mockRestore();
      vi.unstubAllGlobals();
    }
  });

  it('renders sourced RSS news sentiment and Rust ML ModelCard with honest deterministic fallback', async () => {
    const refreshNewsSpy = vi.spyOn(api, 'refreshNewsSentiment').mockResolvedValue([
      {
        document: {
          id: 'news-btc-1',
          title: 'Bitcoin spot inflow accelerates across major venues',
          source_name: 'CoinTelegraph RSS',
          source_url: 'https://cointelegraph.com/news/btc-inflow',
          published_ts: 1796515200000,
          received_ts: 1796515260000,
          content_hash: 'abc123',
          summary_text: 'Strong spot accumulation growth reported.',
          language: 'en',
          rights: 'Authorized public RSS summary',
          instrument_tags: ['BINANCE:BTCUSDT:crypto:USDT'],
        },
        sentiment: {
          document_id: 'news-btc-1',
          model_version: 'lexicon_v1',
          score: 0.75,
          uncertainty: 0.33,
          language: 'en',
          evidence_spans: ['inflow', 'growth'],
        },
      },
    ]);
    const fngSpy = vi.spyOn(api, 'getFearAndGreed').mockResolvedValue([
      { value: 64, classification: 'Greed', timestamp_sec: 1796515200 },
    ]);
    const mlSpy = vi.spyOn(api, 'trainEvalMlBaseline').mockResolvedValue({
      model_name: 'L2-Logistic-Directional',
      version: '1.0.0',
      license: 'Apache-2.0',
      features: ['ret1', 'dist_sma20'],
      target_definition: 'next_bar_up',
      train_samples: 334,
      embargo_bars: 5,
      test_samples: 139,
      model_brier_score: 0.253157,
      naive_baseline_brier_score: 0.250681,
      model_accuracy: 0.482,
      naive_baseline_accuracy: 0.5,
      psi_drift: 0.0412,
      calibration_bins: [],
      dataset_sha256: 'deadbeef',
      weights: [0.1, -0.05],
      bias: 0.0,
      model_log_loss: 0.699498,
      naive_baseline_log_loss: 0.694512,
      model_balanced_accuracy: 0.4717,
      naive_baseline_balanced_accuracy: 0.5,
    });
    const view = render(<App />);
    try {
      fireEvent.click(screen.getByRole('button', { name: /More \/ Labs/i }));
      fireEvent.click(screen.getByRole('button', { name: 'Sentiment' }));
      fireEvent.click(screen.getByRole('button', { name: 'Refresh News & Sentiment' }));
      expect(await screen.findByText('CoinTelegraph RSS')).toBeInTheDocument();
      const link = screen.getByRole('link', { name: 'Bitcoin spot inflow accelerates across major venues' });
      expect(link).toHaveAttribute('href', 'https://cointelegraph.com/news/btc-inflow');
      expect(screen.getByText('+0.75')).toBeInTheDocument();
      expect(screen.getByText('Greed')).toBeInTheDocument();

      fireEvent.click(screen.getByRole('button', { name: 'Historical Test' }));
      const evalBtn = screen.getByRole('button', { name: 'Evaluate Rust ML Baseline' });
      expect(evalBtn.className).not.toContain('mp-btn-primary');
      fireEvent.click(evalBtn);
      expect(await screen.findByText('0.253157')).toBeInTheDocument();
      expect(screen.getByText('L2-Logistic-Directional (v1.0.0)')).toBeInTheDocument();
      expect(screen.getByText(/production signals remain deterministic/i)).toBeInTheDocument();
    } finally {
      view.unmount();
      refreshNewsSpy.mockRestore();
      fngSpy.mockRestore();
      mlSpy.mockRestore();
    }
  });

  it('opens dual-level ConceptHelpButton explanations and closes cleanly', async () => {
    const view = render(<App />);
    try {
      await waitFor(() => expect(screen.getByText('Signal Inspector')).toBeInTheDocument());
      fireEvent.click(screen.getByRole('button', { name: 'Explain Relative Strength Index (RSI)' }));
      const dialog = screen.getByRole('dialog', { name: 'Relative Strength Index (RSI)' });
      expect(dialog).toBeInTheDocument();
      expect(screen.getByText('Simple explanation')).toBeInTheDocument();
      expect(screen.getByText('Technical explanation')).toBeInTheDocument();
      expect(screen.getByText(/Wilder smoothing/)).toBeInTheDocument();
      fireEvent.click(screen.getByRole('button', { name: 'Close Relative Strength Index (RSI)' }));
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    } finally {
      view.unmount();
    }
  });
});
