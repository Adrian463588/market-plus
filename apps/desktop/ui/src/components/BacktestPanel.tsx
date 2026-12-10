import { useState } from 'react';
import type { Locale } from '../i18n';
import {
  api,
  BacktestReport,
  canonicalKey,
  Instrument,
  ModelCard,
  QuantBacktestReport,
  SweepReport,
} from '../ipc';
import { ConceptHelpButton } from './ConceptHelpButton';
import { DisclaimerNote } from './DisclaimerNote';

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
  const [presetId, setPresetId] = useState<'sma-cross' | 'rsi-mean-reversion' | 'donchian-breakout' | 'buy-and-hold'>('sma-cross');
  const [quantReport, setQuantReport] = useState<QuantBacktestReport | null>(null);
  const [sweepReport, setSweepReport] = useState<SweepReport | null>(null);
  const [quantBusy, setQuantBusy] = useState(false);
  const [quantErr, setQuantErr] = useState<string | null>(null);
  const [manifestNotice, setManifestNotice] = useState<string | null>(null);

  const copyManifest = async () => {
    if (!quantReport) return;
    const payload = JSON.stringify(
      quantReport.manifest ?? {
        strategy_id: quantReport.strategy_id,
        config_hash: quantReport.config_hash,
        data_hash: quantReport.data_hash,
        engine_version: quantReport.engine_version,
      },
      null,
      2,
    );
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(payload);
      }
      setManifestNotice(`Copied manifest (${quantReport.config_hash.slice(0, 12)}).`);
    } catch {
      setManifestNotice('Clipboard unavailable; manifest JSON generated in view.');
    }
  };

  const runQuantPreset = async () => {
    setQuantBusy(true);
    setQuantErr(null);
    try {
      const rep = await api.runQuantBacktest(canonicalKey(selectedInstrument.id), presetId);
      setQuantReport(rep);
    } catch (e) {
      setQuantErr(e instanceof Error ? e.message : String(e));
    } finally {
      setQuantBusy(false);
    }
  };

  const runSweep = async () => {
    setQuantBusy(true);
    setQuantErr(null);
    try {
      const sw = await api.runQuantSweep(canonicalKey(selectedInstrument.id), [5, 10, 20], [20, 50, 100]);
      setSweepReport(sw);
    } catch (e) {
      setQuantErr(e instanceof Error ? e.message : String(e));
    } finally {
      setQuantBusy(false);
    }
  };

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

      <div className="mp-card" style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
          <div>
            <strong>Declarative Quant Engine &amp; Market Rules ({selectedInstrument.id.symbol})</strong>
            <div className="mp-muted" style={{ fontSize: '12px' }}>
              Next-bar open fills · T+2 settlement, ARA/ARB &amp; zero-volume rejection · Reproducible config &amp; data hashes
            </div>
          </div>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
            <label htmlFor="mp-quant-preset" className="mp-sr-only">Strategy preset</label>
            <select
              id="mp-quant-preset"
              value={presetId}
              onChange={(e) => setPresetId(e.target.value as typeof presetId)}
              style={{
                minHeight: '36px',
                padding: '4px 10px',
                borderRadius: 'var(--mp-radius-sm)',
                border: '1px solid var(--mp-border-strong)',
                background: 'var(--mp-surface)',
                color: 'var(--mp-ink)',
              }}
            >
              <option value="sma-cross">SMA Cross (20/50)</option>
              <option value="rsi-mean-reversion">RSI Mean Reversion (14)</option>
              <option value="donchian-breakout">Donchian Breakout (20/10)</option>
              <option value="buy-and-hold">Buy &amp; Hold Benchmark</option>
            </select>
            <button type="button" className="mp-btn" disabled={quantBusy} aria-busy={quantBusy} onClick={runQuantPreset}>
              {quantBusy ? 'Running…' : 'Run Preset'}
            </button>
            <button type="button" className="mp-btn" disabled={quantBusy} aria-busy={quantBusy} onClick={runSweep}>
              Run Parameter Sweep
            </button>
          </div>
        </div>
        {quantErr && <div className="mp-banner mp-banner-warn">{quantErr}</div>}
        {quantReport && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px', fontSize: '12px', fontVariantNumeric: 'tabular-nums' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
              <div className="mp-muted">
                Profile: <strong>{quantReport.profile_id}</strong> · Config SHA: <code>{quantReport.config_hash.slice(0, 12)}</code> ·
                Data SHA: <code>{quantReport.data_hash.slice(0, 12)}</code> · Engine {quantReport.engine_version}
                {quantReport.manifest && (
                  <>
                    {' '}
                    · Calendar: <code>{quantReport.manifest.calendar_id}</code> · Seed: {quantReport.manifest.seed}
                  </>
                )}
              </div>
              <button type="button" className="mp-btn" onClick={copyManifest}>
                Copy Manifest JSON
              </button>
            </div>
            {manifestNotice && (
              <div className="mp-muted" role="status" aria-live="polite">
                {manifestNotice}
              </div>
            )}
            {quantReport.cost_breakdown && (
              <div
                style={{
                  display: 'flex',
                  gap: '12px',
                  flexWrap: 'wrap',
                  alignItems: 'center',
                  padding: '8px 10px',
                  borderRadius: 'var(--mp-radius-sm)',
                  background: 'var(--mp-surface-alt)',
                  border: '1px solid var(--mp-border)',
                }}
              >
                <span className={quantReport.cost_breakdown.ledger_reconciled ? 'mp-badge mp-badge-up' : 'mp-badge mp-badge-amber'}>
                  {quantReport.cost_breakdown.ledger_reconciled ? '✓ Ledger Reconciled' : '⚠ Ledger Diff'}
                </span>
                <span>Gross: {quantReport.cost_breakdown.gross_pnl.toFixed(0)}</span>
                <span>Fees: -{quantReport.cost_breakdown.total_fees.toFixed(0)}</span>
                <span>Slippage: -{quantReport.cost_breakdown.total_slippage.toFixed(0)}</span>
                <span>Spread: -{quantReport.cost_breakdown.total_spread_cost.toFixed(0)}</span>
                <strong>
                  Net: {quantReport.cost_breakdown.net_pnl >= 0 ? '+' : ''}
                  {quantReport.cost_breakdown.net_pnl.toFixed(0)}
                </strong>
                <span>Expectancy: {quantReport.cost_breakdown.expectancy.toFixed(0)}/trade</span>
              </div>
            )}
            <table className="mp-table">
              <thead>
                <tr>
                  <th>Return %</th>
                  <th>CAGR %</th>
                  <th>Sharpe</th>
                  <th>Calmar</th>
                  <th>Max DD (Dur)</th>
                  <th>Alpha / Beta / IR</th>
                  <th>Trades (Rej)</th>
                </tr>
              </thead>
              <tbody>
                <tr>
                  <td>{quantReport.metrics.total_return_pct.toFixed(2)}%</td>
                  <td>{quantReport.metrics.cagr_pct.toFixed(2)}%</td>
                  <td>{quantReport.metrics.sharpe.toFixed(2)}</td>
                  <td>{quantReport.metrics.calmar.toFixed(2)}</td>
                  <td className="mp-down">
                    {quantReport.metrics.max_drawdown_pct.toFixed(2)}% ({quantReport.metrics.max_drawdown_duration_bars}b)
                  </td>
                  <td>
                    {quantReport.metrics.alpha.toFixed(2)}% / {quantReport.metrics.beta.toFixed(2)} /{' '}
                    {quantReport.metrics.information_ratio.toFixed(2)}
                  </td>
                  <td>
                    {quantReport.metrics.trade_count} ({quantReport.metrics.rejected_fills})
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        )}
        {sweepReport && (
          <div className="mp-banner mp-banner-warn" style={{ fontSize: '12px' }}>
            {sweepReport.deflated_sharpe_warning} (Best: fast={sweepReport.best_fast}, slow={sweepReport.best_slow})
          </div>
        )}
        <DisclaimerNote context="backtest" compact />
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
