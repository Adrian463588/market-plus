import React, { useState } from 'react';
import { AnalystConsensusReport, api, OllamaHealth } from '../ipc';
import { DisclaimerNote } from './DisclaimerNote';

interface AiAnalystsPanelProps {
  instrumentKey: string;
  symbol: string;
  ollamaHealth: OllamaHealth | null;
}

export const AiAnalystsPanel: React.FC<AiAnalystsPanelProps> = ({
  instrumentKey,
  symbol,
  ollamaHealth,
}) => {
  const localModels = (ollamaHealth?.available_models ?? []).filter((m) => !m.includes(':cloud'));
  const [selectedModel, setSelectedModel] = useState<string>(() => localModels[0] ?? 'gemma4:e2b');
  const [consensus, setConsensus] = useState<AnalystConsensusReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const runAnalysts = async () => {
    setBusy(true);
    setErr(null);
    try {
      const rep = await api.runAiAnalysts(instrumentKey, selectedModel);
      setConsensus(rep);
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
          <strong>Local Multi-Role AI Analysts ({symbol})</strong>
          <div className="mp-muted" style={{ fontSize: '12px' }}>
            Loopback Ollama only · Technical, News/Sentiment &amp; Risk briefs validated for 100% numeric faithfulness
          </div>
        </div>
        <div style={{ display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
          <label htmlFor="mp-local-model-select" className="mp-sr-only">
            Local Ollama model
          </label>
          <select
            id="mp-local-model-select"
            value={selectedModel}
            onChange={(e) => setSelectedModel(e.target.value)}
            style={{
              minHeight: '36px',
              padding: '4px 10px',
              borderRadius: 'var(--mp-radius-sm)',
              border: '1px solid var(--mp-border-strong)',
              background: 'var(--mp-surface)',
              color: 'var(--mp-ink)',
            }}
          >
            {(localModels.length > 0 ? localModels : ['gemma4:e2b']).map((m) => (
              <option key={m} value={m}>
                {m} (local)
              </option>
            ))}
          </select>
          <button type="button" className="mp-btn mp-btn-primary" disabled={busy} onClick={runAnalysts}>
            {busy ? 'Analyzing…' : 'Run Multi-Role Analysts'}
          </button>
        </div>
      </div>

      {err && <div className="mp-banner mp-banner-warn">{err}</div>}

      {consensus && (
        <>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
            <span className={consensus.offline_fallback ? 'mp-badge mp-badge-amber' : 'mp-badge mp-badge-up'}>
              {consensus.offline_fallback ? 'Deterministic FactBundle Summary' : `Verified Local Model: ${consensus.model_used}`}
            </span>
            <span className="mp-muted" style={{ fontSize: '12px' }}>
              Facts cited: {consensus.cited_fact_ids.join(', ') || 'None'}
            </span>
          </div>

          <div
            style={{
              padding: '12px',
              borderRadius: 'var(--mp-radius-sm)',
              background: 'var(--mp-pastel-blue)',
              border: '1px solid var(--mp-border)',
              fontSize: '13px',
            }}
          >
            <strong>Lead Synthesizer:</strong> {consensus.synthesis}
          </div>

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))', gap: '10px' }}>
            {consensus.roles.map((r) => (
              <div
                key={r.role}
                style={{
                  padding: '10px',
                  borderRadius: 'var(--mp-radius-sm)',
                  background: 'var(--mp-surface-alt)',
                  border: '1px solid var(--mp-border)',
                  fontSize: '12px',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: '4px',
                }}
              >
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <strong>{r.role}</strong>
                  <span className="mp-muted">{r.status}</span>
                </div>
                <div>{r.summary}</div>
                <div className="mp-muted">IDs: {r.cited_fact_ids.join(', ') || '—'}</div>
              </div>
            ))}
          </div>
        </>
      )}

      <DisclaimerNote context="ai" compact />
    </div>
  );
};
