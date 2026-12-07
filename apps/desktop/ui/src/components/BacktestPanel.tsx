import type { Locale } from '../i18n';
import type { BacktestReport, Instrument, ModelCard } from '../ipc';
import { ConceptHelpButton } from './ConceptHelpButton';

interface BacktestPanelProps {
  selectedInstrument: Instrument;
  interval: string;
  locale: Locale;
  navBacktestLabel: string;
  runBacktestLabel: string;
  backtestEmptyHint: string;
  backtest: BacktestReport | null;
  mlCard: ModelCard | null;
  mlBusy: boolean;
  onRunBacktest: () => void;
  onEvaluateMlBaseline: () => void;
}

export function BacktestPanel({
  selectedInstrument,
  interval,
  locale,
  navBacktestLabel,
  runBacktestLabel,
  backtestEmptyHint,
  backtest,
  mlCard,
  mlBusy,
  onRunBacktest,
  onEvaluateMlBaseline,
}: BacktestPanelProps) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
      <div className="mp-card">
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            flexWrap: 'wrap',
            gap: '8px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
            <strong>
              Walk-Forward {navBacktestLabel} ({selectedInstrument.id.symbol} · {interval})
            </strong>
            <ConceptHelpButton conceptKey="walk_forward" locale={locale} />
          </div>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
            <button className="mp-btn" onClick={onEvaluateMlBaseline} disabled={mlBusy}>
              {mlBusy ? 'Evaluating…' : 'Evaluate Rust ML Baseline'}
            </button>
            <button className="mp-btn mp-btn-primary" onClick={onRunBacktest}>
              {runBacktestLabel}
            </button>
          </div>
        </div>
        {!backtest && (
          <>
            <div className="mp-empty" style={{ marginTop: '12px' }}>
              {backtestEmptyHint}
            </div>
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))',
                gap: '12px',
                marginTop: '14px',
              }}
            >
              <div
                style={{
                  padding: '14px',
                  borderRadius: '10px',
                  background: 'var(--mp-pastel-blue)',
                  border: '1px solid var(--mp-border)',
                }}
              >
                <div className="mp-label">Strategy Rules</div>
                <strong style={{ display: 'block', margin: '4px 0' }}>MA Alignment + RSI Filter</strong>
                <div className="mp-muted" style={{ fontSize: '12px' }}>
                  Enters only on the next bar open after signal confirmation with causal indicators and zero lookahead bias.
                </div>
              </div>
              <div
                style={{
                  padding: '14px',
                  borderRadius: '10px',
                  background: 'var(--mp-pastel-mint)',
                  border: '1px solid var(--mp-border)',
                }}
              >
                <div className="mp-label">Cost &amp; Lot Guardrails</div>
                <strong style={{ display: 'block', margin: '4px 0' }}>Realistic Execution Model</strong>
                <div className="mp-muted" style={{ fontSize: '12px' }}>
                  Applies chronological 70/30 train-test evaluation, venue commissions, market impact slippage, and IDX 100-share lots.
                </div>
              </div>
              <div
                style={{
                  padding: '14px',
                  borderRadius: '10px',
                  background: 'var(--mp-pastel-lavender)',
                  border: '1px solid var(--mp-border)',
                }}
              >
                <div className="mp-label">Quick Start</div>
                <strong style={{ display: 'block', margin: '4px 0' }}>Three-Step Run</strong>
                <div className="mp-muted" style={{ fontSize: '12px' }}>
                  1. Refresh live prices on Markets or Chart · 2. Click {runBacktestLabel} above · 3. Inspect CAGR, Sharpe, Max DD, and historical entries.
                </div>
              </div>
            </div>
          </>
        )}
        {backtest && (
          <div style={{ marginTop: '12px' }}>
            <p className="mp-muted" style={{ fontSize: '12px' }}>{backtest.assumptions}</p>
            <table className="mp-table">
              <thead>
                <tr>
                  <th>Split</th>
                  <th>Return %</th>
                  <th>CAGR %</th>
                  <th>Sharpe</th>
                  <th>Sortino</th>
                  <th>Max DD %</th>
                  <th>Win Rate</th>
                  <th>Trades</th>
                  <th>Benchmark</th>
                </tr>
              </thead>
              <tbody>
                {[
                  { label: 'In-Sample', m: backtest.in_sample },
                  { label: 'Out-of-Sample', m: backtest.out_of_sample },
                ].map((row) => (
                  <tr key={row.label}>
                    <td><strong>{row.label}</strong></td>
                    <td>{row.m.total_return_pct.toFixed(2)}%</td>
                    <td>{row.m.cagr_pct.toFixed(2)}%</td>
                    <td>{row.m.sharpe.toFixed(2)}</td>
                    <td>{row.m.sortino.toFixed(2)}</td>
                    <td className="mp-down">{row.m.max_drawdown_pct.toFixed(2)}%</td>
                    <td>{row.m.win_rate_pct.toFixed(1)}%</td>
                    <td>{row.m.trade_count}</td>
                    <td>{row.m.benchmark_buy_hold_pct.toFixed(2)}%</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>

      {mlCard && (
        <div className="mp-card">
          <div
            style={{
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
              flexWrap: 'wrap',
              gap: '8px',
            }}
          >
            <strong>
              {mlCard.model_name} (v{mlCard.version})
            </strong>
            <span className="mp-badge mp-badge-blue">
              Train {mlCard.train_samples} · Purged {mlCard.embargo_bars} · Test {mlCard.test_samples}
            </span>
          </div>
          <p className="mp-muted" style={{ fontSize: '12px', marginTop: '6px' }}>
            {mlCard.model_brier_score >= mlCard.naive_baseline_brier_score
              ? 'Naive baseline outperformed or tied this model on out-of-sample Brier score — production signals remain deterministic.'
              : 'Advisory research calibration only; deterministic risk and strategy rules remain authoritative.'}
          </p>
          <table className="mp-table" style={{ marginTop: '8px' }}>
            <thead>
              <tr>
                <th>Metric</th>
                <th>Model</th>
                <th>Naive Baseline</th>
                <th>PSI Drift</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td><strong>Brier Score</strong></td>
                <td>{mlCard.model_brier_score.toFixed(6)}</td>
                <td>{mlCard.naive_baseline_brier_score.toFixed(6)}</td>
                <td rowSpan={3}>{mlCard.psi_drift.toFixed(4)}</td>
              </tr>
              <tr>
                <td><strong>Log Loss</strong></td>
                <td>{mlCard.model_log_loss?.toFixed(6) ?? '—'}</td>
                <td>{mlCard.naive_baseline_log_loss?.toFixed(6) ?? '—'}</td>
              </tr>
              <tr>
                <td><strong>Balanced Accuracy</strong></td>
                <td>{mlCard.model_balanced_accuracy?.toFixed(4) ?? mlCard.model_accuracy.toFixed(4)}</td>
                <td>{mlCard.naive_baseline_balanced_accuracy?.toFixed(4) ?? mlCard.naive_baseline_accuracy.toFixed(4)}</td>
              </tr>
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
