import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import '@testing-library/jest-dom/vitest';
import { CommandBar } from './CommandBar';
import { ForecastCard } from './ForecastCard';
import { BentoGrid } from './BentoGrid';
import { BacktestPanel } from './BacktestPanel';
import { AiAnalystsPanel } from './AiAnalystsPanel';
import { api, type ForecastReport, type Instrument } from '../ipc';

const INSTRUMENTS: Instrument[] = [
  {
    id: { venue: 'IDX', symbol: 'BBCA', asset_class: 'equity', quote_currency: 'IDR' },
    name: 'Bank Central Asia',
    tick_size: '25',
    lot_size: '100',
    timezone: 'Asia/Jakarta',
    sector: 'Financials',
    active: true,
  },
  {
    id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
    name: 'Bitcoin / Tether USD',
    tick_size: '0.01',
    lot_size: '0.00001',
    timezone: 'UTC',
    sector: 'Crypto',
    active: true,
  },
];

describe('Sprint 2 Quant Terminal Components', () => {
  it('dispatches mnemonic commands from CommandBar via Enter', () => {
    const onExecute = vi.fn();
    render(<CommandBar instruments={INSTRUMENTS} onExecute={onExecute} />);
    const input = screen.getByRole('combobox');
    fireEvent.change(input, { target: { value: 'BBCA.JK FC 20' } });
    fireEvent.keyDown(input, { key: 'Enter' });
    expect(onExecute).toHaveBeenCalledTimes(1);
    expect(onExecute.mock.calls[0][0]).toMatchObject({ symbolQuery: 'BBCA', mnemonic: 'FC', arg: '20' });
    expect(onExecute.mock.calls[0][1]?.id.symbol).toBe('BBCA');
  });

  it('renders ForecastCard with calendar, OOS metrics, accessible quantile table, and zero buy/sell directives', () => {
    const sample: ForecastReport = {
      instrument_key: 'IDX:BBCA:equity:IDR',
      horizon_days: 7,
      as_of_ts: 1700000000000,
      maturity_ts: 1700604800000,
      spot_price: 9500,
      q10_ret: -0.032,
      q50_ret: 0,
      q90_ret: 0.032,
      q10_price: 9200,
      q50_price: 9500,
      q90_price: 9809,
      model_name: 'M1-EWMA-StudentT',
      promoted: false,
      status_label: 'baseline, no edge detected',
      folds_evaluated: 10,
      pinball_loss_oos: 0.0112,
      baseline_m0_pinball: 0.012,
      baseline_m1_pinball: 0.0112,
      mase: 1.0,
      coverage_80_oos: 0.81,
      ci90_improvement_low: -0.002,
      ci90_improvement_high: 0.001,
      pit_bins: [2, 8, 8, 2],
      disclaimer: 'Not OJK-licensed advice',
      calendar_id: 'IDX_BEI_WIB_2026_V1',
      mae: 0.014,
      rmse: 0.019,
      directional_accuracy: 0.52,
      sample_count: 28,
      regime_label: 'normal_vol',
    };
    const { container } = render(
      <ForecastCard
        symbol="BBCA"
        horizonDays={7}
        forecast={sample}
        ledger={[]}
        busy={false}
        onHorizonChange={vi.fn()}
        onRunForecast={vi.fn()}
        onScoreLedger={vi.fn()}
      />,
    );
    expect(screen.getByText(/baseline, no edge detected/i)).toBeInTheDocument();
    expect(screen.getByText(/IDX_BEI_WIB_2026_V1/)).toBeInTheDocument();
    expect(screen.getByRole('table', { name: /Quantile forecast table for BBCA/i })).toBeInTheDocument();
    expect(screen.getByRole('note')).toHaveTextContent(/not OJK-licensed investment advice/i);
    expect(container.textContent).not.toMatch(/\b(Buy now|Sell now|Strong buy)\b/i);
  });

  it('reorders BentoGrid tiles via button click cleanly', () => {
    localStorage.clear();
    const { container } = render(
      <BentoGrid
        layoutId="test-layout"
        tiles={[
          { id: 'a', title: 'Alpha Tile', spanCols: 6, accentToken: 'var(--mp-pastel-blue)', content: <div>A</div> },
          { id: 'b', title: 'Beta Tile', spanCols: 6, accentToken: 'var(--mp-pastel-mint)', content: <div>B</div> },
        ]}
      />,
    );
    const moveDown = screen.getByRole('button', { name: 'Move Alpha Tile later' });
    fireEvent.click(moveDown);
    const headings = Array.from(container.querySelectorAll('section')).map((s) => s.getAttribute('aria-label'));
    expect(headings).toEqual(['Beta Tile', 'Alpha Tile']);
  });

  it('renders ExperimentManifest, CostBreakdown, and copies manifest JSON in BacktestPanel', async () => {
    const spy = vi.spyOn(api, 'runQuantBacktest').mockResolvedValue({
      simulated: true,
      strategy_id: 'sma-cross',
      strategy_name: 'SMA Cross',
      instrument_key: 'IDX:BBCA:equity:IDR',
      profile_id: 'IDX_EQUITY',
      config_hash: 'abcdef1234567890',
      data_hash: '123456abcdef7890',
      engine_version: '2.6.0',
      metrics: {
        total_return_pct: 6.4,
        cagr_pct: 12.1,
        annual_vol_pct: 18.2,
        sharpe: 0.72,
        sortino: 1.01,
        calmar: 1.4,
        max_drawdown_pct: 8.5,
        max_drawdown_duration_bars: 12,
        turnover: 1.2,
        exposure_pct: 45,
        win_rate_pct: 60,
        profit_factor: 1.5,
        benchmark_return_pct: 4.0,
        alpha: 2.1,
        beta: 0.85,
        information_ratio: 0.44,
        trade_count: 6,
        rejected_fills: 0,
        annual_trading_days: 242,
      },
      rejected_reasons: [],
      disclaimer: 'Historical test only.',
      manifest: {
        manifest_id: 'man-001',
        strategy_id: 'sma-cross',
        strategy_version: '1.0.0',
        config_hash: 'abcdef1234567890',
        data_hash: '123456abcdef7890',
        calendar_id: 'IDX_BEI_WIB_2026_V1',
        engine_version: '2.6.0',
        seed: 42,
        fee_bps: 20,
        slippage_bps: 10,
        spread_bps: 0,
        sample_bars: 120,
        universe: 'IDX:BBCA:equity:IDR',
      },
      cost_breakdown: {
        gross_pnl: 850000,
        total_fees: 45000,
        total_slippage: 12000,
        total_spread_cost: 0,
        net_pnl: 793000,
        expectancy: 264333,
        ledger_reconciled: true,
        ledger_diff: 0,
      },
    });
    render(
      <BacktestPanel
        selectedInstrument={INSTRUMENTS[0]}
        interval="1d"
        locale="en"
        navBacktestLabel="Historical Test"
        runBacktestLabel="Run Historical Test"
        backtestEmptyHint="Run test"
        backtest={null}
        mlCard={null}
        mlBusy={false}
        onRunBacktest={vi.fn()}
        onEvaluateMlBaseline={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByRole('button', { name: 'Run Preset' }));
    await waitFor(() => expect(screen.getByText(/✓ Ledger Reconciled/)).toBeInTheDocument());
    expect(screen.getByText(/Seed: 42/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Copy Manifest JSON' }));
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(/manifest/i));
    spy.mockRestore();
  });

  it('searches FTS5 local corpus and exports Obsidian Markdown memo in AiAnalystsPanel', async () => {
    const searchSpy = vi.spyOn(api, 'searchResearchCorpus').mockResolvedValue([
      {
        id: 'ev-1',
        source: 'idx_filing',
        available_ts: 1796000000000,
        title: 'BBCA Q3 2026 Filing',
        excerpt: 'NIM expanded to 5.7% with CASA ratio at 81.2%.',
        score: -1.2,
      },
    ]);
    const exportSpy = vi
      .spyOn(api, 'exportResearchMemoMarkdown')
      .mockResolvedValue('# Research Memo — BBCA\nAnalysis only.');
    const anchorClickSpy = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {});
    render(<AiAnalystsPanel instrumentKey="IDX:BBCA:equity:IDR" symbol="BBCA" ollamaHealth={null} />);
    fireEvent.change(screen.getByLabelText(/Search local research corpus/i), { target: { value: 'NIM' } });
    fireEvent.click(screen.getByRole('button', { name: 'Search Corpus' }));
    await waitFor(() => expect(screen.getByText(/BBCA Q3 2026 Filing/)).toBeInTheDocument());
    fireEvent.click(screen.getByRole('button', { name: /Export Obsidian Memo/i }));
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(/Exported BBCA-research-memo\.md/i));
    anchorClickSpy.mockRestore();
    searchSpy.mockRestore();
    exportSpy.mockRestore();
  });
});
