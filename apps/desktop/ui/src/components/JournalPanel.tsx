import type { FormEvent } from 'react';
import type { Locale } from '../i18n';
import {
  api,
  JournalTrackRecord,
  ManualPosition,
  RecommendationWithEval,
} from '../ipc';
import { ConceptHelpButton } from './ConceptHelpButton';

interface JournalPanelProps {
  locale: Locale;
  journalBanner: string;
  evaluateJournalLabel: string;
  journalTrack: JournalTrackRecord | null;
  recommendations: RecommendationWithEval[];
  manualPositions: ManualPosition[];
  manSide: 'long' | 'short';
  manEntry: string;
  manQty: string;
  manNotes: string;
  closeExitPrices: Record<string, string>;
  onEvaluateJournal: () => void;
  onAddManualPosition: (e: FormEvent) => void;
  onChangeManSide: (val: 'long' | 'short') => void;
  onChangeManEntry: (val: string) => void;
  onChangeManQty: (val: string) => void;
  onChangeManNotes: (val: string) => void;
  onChangeCloseExitPrice: (id: string, val: string) => void;
  onRefreshJournalState: () => Promise<void>;
}

export function JournalPanel({
  locale,
  journalBanner,
  evaluateJournalLabel,
  journalTrack,
  recommendations,
  manualPositions,
  manSide,
  manEntry,
  manQty,
  manNotes,
  closeExitPrices,
  onEvaluateJournal,
  onAddManualPosition,
  onChangeManSide,
  onChangeManEntry,
  onChangeManQty,
  onChangeManNotes,
  onChangeCloseExitPrice,
  onRefreshJournalState,
}: JournalPanelProps) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
      <div className="mp-card">
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            marginBottom: '12px',
            gap: '8px',
            flexWrap: 'wrap',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '6px', flexWrap: 'wrap' }}>
            <span className="mp-badge mp-badge-blue">{journalBanner}</span>
            <ConceptHelpButton conceptKey="sqlite_wal" locale={locale} label="Explain local WAL journal storage" />
          </div>
          <button className="mp-btn mp-btn-primary" onClick={onEvaluateJournal}>
            {evaluateJournalLabel}
          </button>
        </div>
        {journalTrack ? (
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(auto-fit, minmax(140px, 1fr))',
              gap: '8px',
              fontSize: '13px',
            }}
          >
            <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
              <div className="mp-muted">Logged / Open</div>
              <strong>{journalTrack.total_logged} / {journalTrack.open_count}</strong>
            </div>
            <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
              <div className="mp-muted">Wins / Losses</div>
              <strong>
                <span className="mp-up">{journalTrack.wins}W</span> /{' '}
                <span className="mp-down">{journalTrack.losses}L</span>
              </strong>
            </div>
            <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
              <div className="mp-muted">Hit Rate</div>
              <strong>{journalTrack.hit_rate_pct !== null ? `${journalTrack.hit_rate_pct.toFixed(1)}%` : 'N/A'}</strong>
            </div>
            <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
              <div className="mp-muted">Expectancy</div>
              <strong>{journalTrack.expectancy_r !== null ? `${journalTrack.expectancy_r.toFixed(2)}R` : 'N/A'}</strong>
            </div>
          </div>
        ) : (
          <div className="mp-empty">Run live research on any symbol to log recommendations automatically.</div>
        )}
      </div>

      <div className="mp-card">
        <strong>Immutable Recommendation Log</strong>
        {recommendations.length === 0 ? (
          <p className="mp-muted" style={{ marginTop: '8px' }}>No recommendations recorded yet.</p>
        ) : (
          <table className="mp-table" style={{ marginTop: '8px' }}>
            <thead>
              <tr>
                <th>Issued</th>
                <th>Symbol</th>
                <th>Dir</th>
                <th>Entry Zone</th>
                <th>SL / TP1</th>
                <th>Outcome</th>
              </tr>
            </thead>
            <tbody>
              {recommendations.map((item) => (
                <tr key={item.entry.id}>
                  <td className="mp-muted">{new Date(item.entry.issued_as_of_ts).toISOString().slice(0, 16)}</td>
                  <td>
                    <strong>{item.entry.instrument_id.symbol}</strong> ({item.entry.provider_id})
                  </td>
                  <td>{item.entry.direction}</td>
                  <td>{item.entry.entry_low}–{item.entry.entry_high}</td>
                  <td>{item.entry.stop_loss} / {item.entry.tp1}</td>
                  <td>
                    {item.eval
                      ? `${item.eval.status}${item.eval.realized_r !== null ? ` (${item.eval.realized_r.toFixed(2)}R)` : ''}${item.eval.same_candle_ambiguous ? ' [same-bar conservative SL]' : ''}`
                      : 'open'}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      <div className="mp-card">
        <strong>Manual Position Notes (Analysis Tracking Only — No Execution)</strong>
        <form
          onSubmit={onAddManualPosition}
          style={{
            display: 'flex',
            gap: '10px',
            flexWrap: 'wrap',
            alignItems: 'flex-end',
            marginTop: '10px',
          }}
        >
          <div className="mp-field">
            <label className="mp-label" htmlFor="mp-man-side">Side</label>
            <select
              id="mp-man-side"
              className="mp-input"
              value={manSide}
              onChange={(e) => onChangeManSide(e.target.value as 'long' | 'short')}
            >
              <option value="long">Long</option>
              <option value="short">Short</option>
            </select>
          </div>
          <div className="mp-field">
            <label className="mp-label" htmlFor="mp-man-entry">Entry Price</label>
            <input
              id="mp-man-entry"
              className="mp-input"
              value={manEntry}
              onChange={(e) => onChangeManEntry(e.target.value)}
            />
          </div>
          <div className="mp-field">
            <label className="mp-label" htmlFor="mp-man-qty">Units / Lots</label>
            <input
              id="mp-man-qty"
              className="mp-input"
              value={manQty}
              onChange={(e) => onChangeManQty(e.target.value)}
            />
          </div>
          <div className="mp-field" style={{ flex: 1, minWidth: '180px' }}>
            <label className="mp-label" htmlFor="mp-man-notes">Note</label>
            <input
              id="mp-man-notes"
              className="mp-input"
              value={manNotes}
              onChange={(e) => onChangeManNotes(e.target.value)}
              placeholder="Setup rationale"
            />
          </div>
          <button type="submit" className="mp-btn">Log Manual Position</button>
        </form>
        {manualPositions.length > 0 && (
          <table className="mp-table" style={{ marginTop: '12px' }}>
            <thead>
              <tr>
                <th>Symbol</th>
                <th>Side</th>
                <th>Entry</th>
                <th>Qty</th>
                <th>Status</th>
                <th>Close</th>
              </tr>
            </thead>
            <tbody>
              {manualPositions.map((p) => (
                <tr key={p.id}>
                  <td><strong>{p.instrument_id.symbol}</strong></td>
                  <td>{p.side}</td>
                  <td>{p.entry_price}</td>
                  <td>{p.qty}</td>
                  <td>{p.status}{p.exit_price !== null ? ` @ ${p.exit_price}` : ''}</td>
                  <td>
                    {p.status === 'open' && (
                      <div style={{ display: 'flex', gap: '6px' }}>
                        <input
                          aria-label={`Exit price for ${p.id}`}
                          className="mp-input"
                          style={{ width: '90px' }}
                          value={closeExitPrices[p.id] ?? ''}
                          placeholder="Exit px"
                          onChange={(e) => onChangeCloseExitPrice(p.id, e.target.value)}
                        />
                        <button
                          type="button"
                          className="mp-btn"
                          onClick={async () => {
                            const px = Number(closeExitPrices[p.id] ?? p.entry_price);
                            await api.closeManualPosition(p.id, px);
                            await onRefreshJournalState();
                          }}
                        >
                          Close
                        </button>
                      </div>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
