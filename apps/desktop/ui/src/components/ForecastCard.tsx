import React from 'react';
import { ForecastReport, ForecastWithEvaluation } from '../ipc';
import { DisclaimerNote } from './DisclaimerNote';

interface ForecastCardProps {
  symbol: string;
  horizonDays: 7 | 20;
  forecast: ForecastReport | null;
  ledger: ForecastWithEvaluation[];
  busy: boolean;
  embedded?: boolean;
  onHorizonChange: (h: 7 | 20) => void;
  onRunForecast: () => void;
  onScoreLedger: () => void;
}

export const ForecastCard: React.FC<ForecastCardProps> = ({
  symbol,
  horizonDays,
  forecast,
  ledger,
  busy,
  embedded = false,
  onHorizonChange,
  onRunForecast,
  onScoreLedger,
}) => {
  const dirIcon = (r: number) => (r >= 0 ? '▲ +' : '▼ ');

  return (
    <div className={embedded ? undefined : 'mp-card'} style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
        {!embedded && (
          <div>
            <strong>
              Quantile Forecast ({symbol} · {horizonDays}D)
            </strong>
            <div className="mp-muted" style={{ fontSize: '12px' }}>
              Projected {horizonDays}-day price bounds (10th, 50th, and 90th percentile) from historical volatility
            </div>
          </div>
        )}
        <div style={{ display: 'flex', gap: '6px', flexWrap: 'wrap' }}>
          <button
            type="button"
            className={horizonDays === 7 ? 'mp-btn mp-btn-primary' : 'mp-btn'}
            aria-pressed={horizonDays === 7}
            onClick={() => onHorizonChange(7)}
          >
            7D
          </button>
          <button
            type="button"
            className={horizonDays === 20 ? 'mp-btn mp-btn-primary' : 'mp-btn'}
            aria-pressed={horizonDays === 20}
            onClick={() => onHorizonChange(20)}
          >
            20D
          </button>
          <button type="button" className="mp-btn" onClick={onScoreLedger} title="Evaluate matured historical forecasts against realized prices">
            Check Past Results
          </button>
          <button
            type="button"
            className="mp-btn mp-btn-primary"
            disabled={busy}
            aria-busy={busy}
            onClick={onRunForecast}
          >
            {busy ? 'Running…' : `Run ${horizonDays}D Forecast`}
          </button>
        </div>
      </div>

      {!forecast ? (
        <div className="mp-empty">
          Run a {horizonDays}-day forecast to inspect projected price bounds, empirical coverage, and baseline checks.
        </div>
      ) : (
        <>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
            <span
              className="mp-badge"
              style={{
                background: forecast.promoted ? 'var(--mp-pastel-mint)' : 'var(--mp-pastel-amber)',
                color: 'var(--mp-ink)',
              }}
            >
              {forecast.promoted ? `✓ Promoted: ${forecast.model_name}` : `⚠ ${forecast.status_label}`}
            </span>
            <span className="mp-muted" style={{ fontSize: '12px', fontVariantNumeric: 'tabular-nums' }}>
              Active model: <strong>{forecast.model_name}</strong> · Folds: {forecast.folds_evaluated} · Samples:{' '}
              {forecast.sample_count ?? forecast.folds_evaluated} · Coverage:{' '}
              {(forecast.coverage_80_oos * 100).toFixed(1)}% · Calendar:{' '}
              <code>{forecast.calendar_id ?? 'N/A'}</code> · Regime:{' '}
              <strong>{forecast.regime_label ?? 'normal_vol'}</strong>
            </span>
          </div>

          <div
            className="mp-muted"
            style={{
              display: 'flex',
              gap: '12px',
              flexWrap: 'wrap',
              fontSize: '12px',
              fontVariantNumeric: 'tabular-nums',
            }}
          >
            <span>MAE: {forecast.mae !== undefined ? forecast.mae.toFixed(4) : '—'}</span>
            <span>RMSE: {forecast.rmse !== undefined ? forecast.rmse.toFixed(4) : '—'}</span>
            <span>MASE: {forecast.mase.toFixed(3)}</span>
            <span>
              Dir. Acc.:{' '}
              {forecast.directional_accuracy !== undefined
                ? `${(forecast.directional_accuracy * 100).toFixed(1)}%`
                : '—'}
            </span>
          </div>

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: '10px', fontVariantNumeric: 'tabular-nums' }}>
            <div style={{ padding: '10px', borderRadius: 'var(--mp-radius-sm)', background: 'var(--mp-pastel-rose)', border: '1px solid var(--mp-border)' }}>
              <div className="mp-label">Lower 10% (q10)</div>
              <strong>{forecast.q10_price.toFixed(2)}</strong>
              <div style={{ fontSize: '12px', color: 'var(--mp-down)' }}>
                {dirIcon(forecast.q10_ret)}
                {(forecast.q10_ret * 100).toFixed(2)}%
              </div>
            </div>
            <div style={{ padding: '10px', borderRadius: 'var(--mp-radius-sm)', background: 'var(--mp-pastel-blue)', border: '1px solid var(--mp-border)' }}>
              <div className="mp-label">Median 50% (q50)</div>
              <strong>{forecast.q50_price.toFixed(2)}</strong>
              <div style={{ fontSize: '12px', color: forecast.q50_ret >= 0 ? 'var(--mp-up)' : 'var(--mp-down)' }}>
                {dirIcon(forecast.q50_ret)}
                {(forecast.q50_ret * 100).toFixed(2)}%
              </div>
            </div>
            <div style={{ padding: '10px', borderRadius: 'var(--mp-radius-sm)', background: 'var(--mp-pastel-mint)', border: '1px solid var(--mp-border)' }}>
              <div className="mp-label">Upper 90% (q90)</div>
              <strong>{forecast.q90_price.toFixed(2)}</strong>
              <div style={{ fontSize: '12px', color: 'var(--mp-up)' }}>
                {dirIcon(forecast.q90_ret)}
                {(forecast.q90_ret * 100).toFixed(2)}%
              </div>
            </div>
            <div style={{ padding: '10px', borderRadius: 'var(--mp-radius-sm)', background: 'var(--mp-surface-alt)', border: '1px solid var(--mp-border)' }}>
              <div className="mp-label">OOS Pinball Loss</div>
              <strong>{forecast.pinball_loss_oos.toFixed(4)}</strong>
              <div className="mp-muted" style={{ fontSize: '11px' }}>
                M0 {forecast.baseline_m0_pinball.toFixed(4)} · M1 {forecast.baseline_m1_pinball.toFixed(4)}
              </div>
            </div>
          </div>

          <div style={{ overflowX: 'auto' }}>
            <table
              className="mp-table"
              aria-label={`Quantile forecast table for ${symbol}`}
              style={{ width: '100%', fontSize: '12px', fontVariantNumeric: 'tabular-nums' }}
            >
              <thead>
                <tr>
                  <th scope="col">Quantile</th>
                  <th scope="col">Projected Price</th>
                  <th scope="col">Forward Log-Return</th>
                  <th scope="col">Direction</th>
                </tr>
              </thead>
              <tbody>
                {[
                  { label: 'P10 (Lower)', px: forecast.q10_price, ret: forecast.q10_ret },
                  { label: 'P50 (Median)', px: forecast.q50_price, ret: forecast.q50_ret },
                  { label: 'P90 (Upper)', px: forecast.q90_price, ret: forecast.q90_ret },
                ].map((q) => (
                  <tr key={q.label}>
                    <td>{q.label}</td>
                    <td>{q.px.toFixed(2)}</td>
                    <td style={{ color: q.ret >= 0 ? 'var(--mp-up)' : 'var(--mp-down)' }}>
                      {dirIcon(q.ret)}
                      {(q.ret * 100).toFixed(2)}%
                    </td>
                    <td>{q.ret >= 0 ? '▲ Positive' : '▼ Negative'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}

      {ledger.length > 0 && (
        <div style={{ overflowX: 'auto' }}>
          <div className="mp-label" style={{ marginBottom: '4px' }}>
            Append-Only Forecast Ledger ({ledger.length} recent)
          </div>
          <table className="mp-table" style={{ width: '100%', fontSize: '12px' }}>
            <thead>
              <tr>
                <th>Horizon</th>
                <th>Model</th>
                <th>Status</th>
                <th>Spot</th>
                <th>q10 / q90</th>
                <th>Realized</th>
              </tr>
            </thead>
            <tbody>
              {ledger.slice(0, 6).map(({ forecast: f, evaluation }) => (
                <tr key={f.id}>
                  <td>{f.horizon_days}D</td>
                  <td>{f.model_name}</td>
                  <td>{f.status_label}</td>
                  <td>{f.spot_price.toFixed(2)}</td>
                  <td>
                    {f.q10_price.toFixed(2)} – {f.q90_price.toFixed(2)}
                  </td>
                  <td>
                    {evaluation
                      ? `${evaluation.realized_price.toFixed(2)} (${evaluation.in_80_band ? 'In 80%' : 'Outside'})`
                      : 'Pending maturity'}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {!embedded && <DisclaimerNote context="forecast" compact />}
    </div>
  );
};
