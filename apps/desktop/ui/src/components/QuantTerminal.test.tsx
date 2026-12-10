import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import '@testing-library/jest-dom/vitest';
import { CommandBar } from './CommandBar';
import { ForecastCard } from './ForecastCard';
import { BentoGrid } from './BentoGrid';
import type { ForecastReport, Instrument } from '../ipc';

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

  it('renders ForecastCard with honest unpromoted baseline label, disclaimer, and zero buy/sell directives', () => {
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
});
