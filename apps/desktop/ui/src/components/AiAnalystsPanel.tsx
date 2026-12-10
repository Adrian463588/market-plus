import React, { useState } from 'react';
import { AnalystConsensusReport, api, EvidenceItem, OllamaHealth } from '../ipc';
import { DisclaimerNote } from './DisclaimerNote';

interface AiAnalystsPanelProps {
  instrumentKey: string;
  symbol: string;
  ollamaHealth: OllamaHealth | null;
  embedded?: boolean;
}

export const AiAnalystsPanel: React.FC<AiAnalystsPanelProps> = ({
  instrumentKey,
  symbol,
  ollamaHealth,
  embedded = false,
}) => {
  const localModels = (ollamaHealth?.available_models ?? []).filter((m) => !m.includes(':cloud'));
  const [selectedModel, setSelectedModel] = useState<string>(() => localModels[0] ?? 'gemma4:e2b');
  const [consensus, setConsensus] = useState<AnalystConsensusReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const [corpusQuery, setCorpusQuery] = useState('');
  const [corpusHits, setCorpusHits] = useState<EvidenceItem[] | null>(null);
  const [corpusBusy, setCorpusBusy] = useState(false);
  const [corpusErr, setCorpusErr] = useState<string | null>(null);
  const [exportStatus, setExportStatus] = useState<string | null>(null);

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

  const searchCorpus = async (e: React.FormEvent) => {
    e.preventDefault();
    const q = corpusQuery.trim();
    if (!q) return;
    setCorpusBusy(true);
    setCorpusErr(null);
    try {
      const rows = await api.searchResearchCorpus(q, instrumentKey, 8);
      setCorpusHits(rows);
    } catch (ex) {
      setCorpusErr(ex instanceof Error ? ex.message : String(ex));
    } finally {
      setCorpusBusy(false);
    }
  };

  const exportObsidianMemo = async () => {
    setExportStatus(null);
    try {
      const md = await api.exportResearchMemoMarkdown(instrumentKey, consensus);
      if (typeof Blob !== 'undefined' && typeof URL !== 'undefined' && typeof URL.createObjectURL === 'function') {
        const blob = new Blob([md], { type: 'text/markdown;charset=utf-8' });
        const href = URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = href;
        link.download = `${symbol}-research-memo.md`;
        document.body.appendChild(link);
        link.click();
        link.remove();
        URL.revokeObjectURL(href);
      }
      setExportStatus(`Exported ${symbol}-research-memo.md (${md.length} chars).`);
    } catch (ex) {
      setExportStatus(ex instanceof Error ? ex.message : String(ex));
    }
  };

  return (
    <div className={embedded ? undefined : 'mp-card'} style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
        {!embedded && (
          <div>
            <strong>AI Research Consensus ({symbol})</strong>
            <div
              className="mp-muted"
              style={{ fontSize: '12px' }}
              title="Runs locally via loopback Ollama (127.0.0.1) with strict numeric faithfulness checks and read-only evidence access"
            >
              Summarizes verified local data across Technical, News, and Risk views
            </div>
          </div>
        )}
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
          <button type="button" className="mp-btn mp-btn-primary" disabled={busy} aria-busy={busy} onClick={runAnalysts}>
            {busy ? 'Analyzing…' : 'Run Multi-Role Analysts'}
          </button>
          <button type="button" className="mp-btn" onClick={exportObsidianMemo}>
            Export Obsidian Memo (.md)
          </button>
        </div>
      </div>

      {exportStatus && (
        <div className="mp-muted" role="status" aria-live="polite" style={{ fontSize: '12px' }}>
          {exportStatus}
        </div>
      )}

      {err && <div className="mp-banner mp-banner-warn">{err}</div>}

      {consensus && (
        <>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
            <span
              className={consensus.offline_fallback ? 'mp-badge mp-badge-amber' : 'mp-badge mp-badge-up'}
              title={`Model: ${consensus.model_used} | Citations: ${consensus.cited_fact_ids.join(', ') || 'None'}`}
            >
              {consensus.offline_fallback ? 'Rule-Based Summary (Ollama Offline)' : `Local Model: ${consensus.model_used}`}
            </span>
            <span className="mp-muted" style={{ fontSize: '12px' }}>
              {consensus.cited_fact_ids.length} verified facts cited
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

      <div style={{ borderTop: '1px solid var(--mp-border)', paddingTop: '10px', display: 'flex', flexDirection: 'column', gap: '8px' }}>
        <form onSubmit={searchCorpus} style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
          <label htmlFor="mp-corpus-search" className="mp-sr-only">
            Search local research corpus (FTS5)
          </label>
          <input
            id="mp-corpus-search"
            type="search"
            value={corpusQuery}
            onChange={(e) => setCorpusQuery(e.target.value)}
            placeholder={`Search local filings, news, and notes for ${symbol}…`}
            style={{
              flex: '1 1 240px',
              minHeight: '36px',
              padding: '6px 10px',
              borderRadius: 'var(--mp-radius-sm)',
              border: '1px solid var(--mp-border-strong)',
              background: 'var(--mp-surface)',
              color: 'var(--mp-ink)',
            }}
          />
          <button type="submit" className="mp-btn" disabled={corpusBusy} aria-busy={corpusBusy}>
            {corpusBusy ? 'Searching…' : 'Search Corpus'}
          </button>
        </form>
        {corpusErr && <div className="mp-banner mp-banner-warn">{corpusErr}</div>}
        {corpusHits !== null && corpusHits.length === 0 && (
          <div className="mp-empty">No indexed FTS5 evidence matches this query for {symbol}.</div>
        )}
        {corpusHits && corpusHits.length > 0 && (
          <ul style={{ margin: 0, paddingLeft: '18px', fontSize: '12px', display: 'flex', flexDirection: 'column', gap: '6px' }}>
            {corpusHits.map((h) => (
              <li key={h.id}>
                <strong>{h.title}</strong> · <span className="mp-muted">{h.source}</span> · {h.excerpt}
              </li>
            ))}
          </ul>
        )}
      </div>

      {!embedded && <DisclaimerNote context="ai" compact />}
    </div>
  );
};
