import type { Locale } from '../i18n';
import {
  AlertRule,
  AlertTriggerEvent,
  api,
  canonicalKey,
  Instrument,
  ScreenerRow,
} from '../ipc';
import { ConceptHelpButton } from './ConceptHelpButton';

interface ScreenerPanelProps {
  interval: string;
  locale: Locale;
  screening: boolean;
  screenMarket: string;
  screenSort: string;
  screenSnapshot: ScreenerRow[] | null;
  screenerRows: ScreenerRow[];
  instruments: Instrument[];
  selectedInstrument: Instrument;
  selectedKey: string;
  alertRulesTitle: string;
  alertRules: AlertRule[];
  alertTriggers: AlertTriggerEvent[];
  alertCond: string;
  alertThreshold: string;
  onRunScreener: () => void;
  onChangeMarket: (val: string) => void;
  onChangeSort: (val: string) => void;
  onSelectInstrument: (inst: Instrument) => void;
  onChangeAlertCond: (val: string) => void;
  onChangeAlertThreshold: (val: string) => void;
  onSetAlertRules: React.Dispatch<React.SetStateAction<AlertRule[]>>;
  onSetAlertTriggers: React.Dispatch<React.SetStateAction<AlertTriggerEvent[]>>;
  onStatusMsg: (msg: string) => void;
  onErrorMsg: (msg: string) => void;
}

export function ScreenerPanel({
  interval,
  locale,
  screening,
  screenMarket,
  screenSort,
  screenSnapshot,
  screenerRows,
  instruments,
  selectedInstrument,
  selectedKey,
  alertRulesTitle,
  alertRules,
  alertTriggers,
  alertCond,
  alertThreshold,
  onRunScreener,
  onChangeMarket,
  onChangeSort,
  onSelectInstrument,
  onChangeAlertCond,
  onChangeAlertThreshold,
  onSetAlertRules,
  onSetAlertTriggers,
  onStatusMsg,
  onErrorMsg,
}: ScreenerPanelProps) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
      <div className="mp-card" aria-busy={screening}>
        <div className="mp-screen-controls">
          <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
            <strong>Market Screener ({interval})</strong>
            <ConceptHelpButton conceptKey="rsi" locale={locale} label="Explain RSI & screener indicators" />
          </div>
          <button className="mp-btn mp-btn-primary" onClick={onRunScreener} disabled={screening}>
            {screening ? 'Screening…' : 'Run Screener'}
          </button>
        </div>
        <div className="mp-screen-controls">
          <label>
            <span id="screener-market-label">Market</span>
            <select
              aria-labelledby="screener-market-label"
              className="mp-input"
              value={screenMarket}
              onChange={(event) => onChangeMarket(event.target.value)}
            >
              <option value="all">All markets</option>
              <option value="equity">IDX</option>
              <option value="crypto">Crypto</option>
              <option value="fx">Forex</option>
            </select>
          </label>
          <label>
            <span id="screener-sort-label">Sort by</span>
            <select
              aria-labelledby="screener-sort-label"
              className="mp-input"
              value={screenSort}
              onChange={(event) => onChangeSort(event.target.value)}
            >
              <option value="gainers">Top gainers</option>
              <option value="losers">Top losers</option>
              <option value="volume">Relative volume</option>
            </select>
          </label>
        </div>
        {screenerRows.length === 0 ? (
          <p className="mp-muted" role="status">
            {screenSnapshot?.length
              ? 'No cached instruments match this market.'
              : 'Load chart history for this timeframe, then run the screener.'}
          </p>
        ) : (
          <div className="mp-screen-table" role="region" tabIndex={0} aria-label="Screener results">
            <table className="mp-table">
              <thead>
                <tr>
                  <th>Symbol</th>
                  <th>Last Close</th>
                  <th>Change %</th>
                  <th title="Latest closed bar vs. the preceding 20 from the same provider">Relative volume</th>
                  <th>RSI(14)</th>
                  <th>SMA20</th>
                  <th>MA Alignment</th>
                  <th>Latest Pattern</th>
                  <th>Source</th>
                </tr>
              </thead>
              <tbody>
                {screenerRows.map((r) => {
                  const instrument = instruments.find(
                    (i) => canonicalKey(i.id) === canonicalKey(r.instrument_id),
                  );
                  return (
                    <tr key={canonicalKey(r.instrument_id)}>
                      <td>
                        {instrument ? (
                          <button className="mp-btn-ghost" onClick={() => onSelectInstrument(instrument)}>
                            {r.instrument_id.symbol}
                          </button>
                        ) : (
                          <strong>{r.instrument_id.symbol}</strong>
                        )}
                      </td>
                      <td>{r.last_close.toFixed(2)}</td>
                      <td className={r.change_comparable === false ? 'mp-muted' : r.change_pct >= 0 ? 'mp-up' : 'mp-down'}>
                        {r.change_comparable === false
                          ? '—'
                          : `${r.change_pct >= 0 ? '+' : ''}${r.change_pct.toFixed(2)}%`}
                      </td>
                      <td>{r.relative_volume == null ? '—' : `${r.relative_volume.toFixed(2)}×`}</td>
                      <td>{r.rsi14?.toFixed(1) ?? '—'}</td>
                      <td>{r.sma20?.toFixed(2) ?? '—'}</td>
                      <td>{r.bullish_alignment ? 'Bullish' : 'Neutral'}</td>
                      <td>{r.latest_pattern ?? '—'}</td>
                      <td>
                        {r.provider_id ?? '—'}
                        {r.as_of_ts != null && (
                          <div className="mp-muted">{new Date(r.as_of_ts).toLocaleString()}</div>
                        )}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <div className="mp-card">
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            marginBottom: '10px',
            flexWrap: 'wrap',
            gap: '8px',
          }}
        >
          <strong>
            {alertRulesTitle} ({selectedInstrument.id.symbol})
          </strong>
          <div style={{ display: 'flex', gap: '8px' }}>
            <button
              className="mp-btn"
              onClick={async () => {
                try {
                  onSetAlertRules(await api.listAlertRules(selectedKey));
                } catch (err) {
                  onErrorMsg(String(err));
                }
              }}
            >
              Load Rules
            </button>
            <button
              className="mp-btn mp-btn-primary"
              onClick={async () => {
                try {
                  const evs = await api.evaluateAlerts(selectedKey, interval);
                  onSetAlertTriggers(evs);
                  onSetAlertRules(await api.listAlertRules(selectedKey));
                  onStatusMsg(`Evaluated alerts: ${evs.length} triggered.`);
                } catch (err) {
                  onErrorMsg(String(err));
                }
              }}
            >
              Evaluate Alerts
            </button>
          </div>
        </div>
        <div
          style={{
            display: 'flex',
            gap: '10px',
            flexWrap: 'wrap',
            marginBottom: '12px',
            alignItems: 'flex-end',
          }}
        >
          <div className="mp-field">
            <label className="mp-label" htmlFor="mp-alert-cond">Condition</label>
            <select
              id="mp-alert-cond"
              className="mp-input"
              value={alertCond}
              onChange={(e) => onChangeAlertCond(e.target.value)}
            >
              <option value="price_above">Price &gt;= Target</option>
              <option value="price_below">Price &lt;= Target</option>
              <option value="rsi_above">RSI(14) &gt;= Target</option>
              <option value="rsi_below">RSI(14) &lt;= Target</option>
              <option value="signal_flip">Signal Score |S| &gt;= Target</option>
            </select>
          </div>
          <div className="mp-field">
            <label className="mp-label" htmlFor="mp-alert-thr">Target Value</label>
            <input
              id="mp-alert-thr"
              className="mp-input"
              value={alertThreshold}
              onChange={(e) => onChangeAlertThreshold(e.target.value)}
              placeholder="10000"
            />
          </div>
          <button
            className="mp-btn mp-btn-primary"
            onClick={async () => {
              try {
                const created = await api.createAlertRule(selectedKey, alertCond, Number(alertThreshold));
                onSetAlertRules((prev) => [created, ...prev]);
                onStatusMsg(`Added alert rule for ${selectedInstrument.id.symbol}.`);
              } catch (err) {
                onErrorMsg(String(err));
              }
            }}
          >
            Add Alert
          </button>
        </div>
        {alertRules.length === 0 ? (
          <p className="mp-muted">No alert rules defined for {selectedInstrument.id.symbol} yet.</p>
        ) : (
          <table className="mp-table">
            <thead>
              <tr>
                <th>Rule ID</th>
                <th>Condition</th>
                <th>Threshold</th>
                <th>Last Triggered</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {alertRules.map((r) => (
                <tr key={r.id}>
                  <td><code>{r.id}</code></td>
                  <td>{r.condition_type}</td>
                  <td>{r.threshold}</td>
                  <td>{r.last_triggered_ts ? new Date(r.last_triggered_ts).toISOString() : 'Never'}</td>
                  <td>
                    <button
                      className="mp-btn"
                      onClick={async () => {
                        try {
                          await api.deleteAlertRule(r.id);
                          onSetAlertRules((prev) => prev.filter((x) => x.id !== r.id));
                        } catch (err) {
                          onErrorMsg(String(err));
                        }
                      }}
                    >
                      Remove
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {alertTriggers.length > 0 && (
          <div style={{ marginTop: '10px', display: 'flex', flexDirection: 'column', gap: '4px' }}>
            {alertTriggers.map((ev) => (
              <div key={ev.rule_id} className="mp-badge mp-badge-amber">
                Triggered: {ev.message}
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
