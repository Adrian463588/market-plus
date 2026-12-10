import React, { useState } from 'react';
import { api, canonicalKey, CompareReport, Instrument } from '../ipc';

interface ComparePanelProps {
  instruments: Instrument[];
  initialKeys?: string[];
}

export const ComparePanel: React.FC<ComparePanelProps> = ({ instruments, initialKeys }) => {
  const [selectedKeys, setSelectedKeys] = useState<string[]>(() =>
    initialKeys && initialKeys.length > 0
      ? initialKeys.slice(0, 4)
      : instruments.slice(0, 3).map((i) => canonicalKey(i.id)),
  );
  const [report, setReport] = useState<CompareReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const toggleKey = (key: string) => {
    setSelectedKeys((prev) => {
      if (prev.includes(key)) return prev.filter((k) => k !== key);
      if (prev.length >= 4) return prev;
      return [...prev, key];
    });
  };

  const runCompare = async () => {
    if (selectedKeys.length === 0) return;
    setBusy(true);
    setErr(null);
    try {
      const res = await api.compareInstruments(selectedKeys);
      setReport(res);
    } catch (e) {
      setErr(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="mp-card" style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
        <div>
          <strong>Multi-Instrument Comparison (Up to 4)</strong>
          <div className="mp-muted" style={{ fontSize: '12px' }}>
            Normalized cumulative return, annualized volatility, and pairwise daily-return correlations
          </div>
        </div>
        <button type="button" className="mp-btn mp-btn-primary" disabled={busy} onClick={runCompare}>
          {busy ? 'Comparing…' : `Compare (${selectedKeys.length}/4)`}
        </button>
      </div>

      <div style={{ display: 'flex', gap: '6px', flexWrap: 'wrap' }}>
        {instruments.slice(0, 12).map((inst) => {
          const k = canonicalKey(inst.id);
          const active = selectedKeys.includes(k);
          return (
            <button
              key={k}
              type="button"
              className={active ? 'mp-btn mp-btn-primary' : 'mp-btn'}
              onClick={() => toggleKey(k)}
            >
              {active ? `✓ ${inst.id.symbol}` : inst.id.symbol}
            </button>
          );
        })}
      </div>

      {err && <div className="mp-banner mp-banner-warn">{err}</div>}

      {report && (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(260px, 1fr))', gap: '12px' }}>
          <table className="mp-table" style={{ width: '100%', fontSize: '12px' }}>
            <thead>
              <tr>
                <th>Instrument</th>
                <th>Bars</th>
                <th>Return</th>
                <th>Ann. Vol</th>
              </tr>
            </thead>
            <tbody>
              {report.instruments.map((row) => (
                <tr key={row.instrument_key}>
                  <td>{row.instrument_key}</td>
                  <td>{row.bar_count}</td>
                  <td style={{ color: row.total_return_pct >= 0 ? 'var(--mp-up)' : 'var(--mp-down)' }}>
                    {row.total_return_pct >= 0 ? '▲ +' : '▼ '}
                    {row.total_return_pct.toFixed(2)}%
                  </td>
                  <td>{row.annualized_vol_pct.toFixed(2)}%</td>
                </tr>
              ))}
            </tbody>
          </table>

          {report.correlations.length > 0 && (
            <table className="mp-table" style={{ width: '100%', fontSize: '12px' }}>
              <thead>
                <tr>
                  <th>Pair A</th>
                  <th>Pair B</th>
                  <th>Correlation</th>
                </tr>
              </thead>
              <tbody>
                {report.correlations.map(([a, b, r]) => (
                  <tr key={`${a}-${b}`}>
                    <td>{a}</td>
                    <td>{b}</td>
                    <td>{r.toFixed(3)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      )}
    </div>
  );
};
