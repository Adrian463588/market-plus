import { api, DiagnosticsSnapshot, ProviderStatus } from '../ipc';

interface SettingsPanelProps {
  vaultKeyName: string;
  vaultKeyVal: string;
  refreshMinutes: 0 | 5 | 15;
  bundlePass: string;
  exportedBundleJson: string | null;
  diagnostics: DiagnosticsSnapshot | null;
  labsBacktest: boolean;
  labsSentiment: boolean;
  onChangeVaultKeyName: (val: string) => void;
  onChangeVaultKeyVal: (val: string) => void;
  onChangeRefreshMinutes: (mins: 0 | 5 | 15) => void;
  onChangeBundlePass: (val: string) => void;
  onSetExportedBundleJson: (val: string) => void;
  onSetProviders: (list: ProviderStatus[]) => void;
  onSetLabsBacktest: (checked: boolean) => void;
  onSetLabsSentiment: (checked: boolean) => void;
  onStatusMsg: (msg: string) => void;
  onErrorMsg: (msg: string) => void;
}

export function SettingsPanel({
  vaultKeyName,
  vaultKeyVal,
  refreshMinutes,
  bundlePass,
  exportedBundleJson,
  diagnostics,
  labsBacktest,
  labsSentiment,
  onChangeVaultKeyName,
  onChangeVaultKeyVal,
  onChangeRefreshMinutes,
  onChangeBundlePass,
  onSetExportedBundleJson,
  onSetProviders,
  onSetLabsBacktest,
  onSetLabsSentiment,
  onStatusMsg,
  onErrorMsg,
}: SettingsPanelProps) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
      <div className="mp-card">
        <strong>Read-Only API Keys (Stored in Windows Credential Manager)</strong>
        <p className="mp-muted" style={{ fontSize: '12px', marginTop: '4px' }}>
          Market Plus is analysis-only and rejects any API key containing trade, withdraw, or order execution permissions.
        </p>
        <div style={{ display: 'flex', gap: '8px', marginTop: '10px', flexWrap: 'wrap' }}>
          <select
            className="mp-input"
            value={vaultKeyName}
            onChange={(e) => onChangeVaultKeyName(e.target.value)}
            aria-label="Select API key type"
          >
            <option value="idx_licensed_api_key">IDX Market Data Key (Read-Only)</option>
            <option value="twelvedata_api_key">Twelve Data FX Key (Read-Only)</option>
            <option value="oanda_v20_api_key">OANDA Practice Read-Only Key</option>
            <option value="coingecko_api_key">CoinGecko API Key (Read-Only)</option>
          </select>
          <input
            type="password"
            className="mp-input"
            placeholder="Paste read-only API key"
            value={vaultKeyVal}
            onChange={(e) => onChangeVaultKeyVal(e.target.value)}
          />
          <button
            className="mp-btn mp-btn-primary"
            onClick={async () => {
              try {
                await api.setProviderCredential(vaultKeyName, vaultKeyVal);
                onChangeVaultKeyVal('');
                onSetProviders(await api.providerStatuses());
                onStatusMsg('Saved read-only API key securely to Windows Credential Manager.');
              } catch (err) {
                onErrorMsg(String(err));
              }
            }}
          >
            Save Key
          </button>
        </div>
      </div>

      <div className="mp-card">
        <strong>Auto-Refresh &amp; Data Retention</strong>
        <div style={{ display: 'flex', gap: '10px', marginTop: '10px', alignItems: 'center', flexWrap: 'wrap' }}>
          <label className="mp-label" htmlFor="mp-refresh-sched">Auto-Refresh Interval</label>
          <select
            id="mp-refresh-sched"
            className="mp-input"
            value={String(refreshMinutes)}
            onChange={(e) => {
              const next = Number(e.target.value);
              const clean: 0 | 5 | 15 = next === 5 ? 5 : next === 15 ? 15 : 0;
              onChangeRefreshMinutes(clean);
              try {
                localStorage.setItem('mp_refresh_min', String(clean));
              } catch {
                /* ignore */
              }
            }}
          >
            <option value="0">Off (Manual Refresh Only)</option>
            <option value="5">Every 5 Minutes</option>
            <option value="15">Every 15 Minutes</option>
          </select>
          <button
            className="mp-btn"
            onClick={async () => {
              try {
                const deleted = await api.pruneRetention(365);
                onStatusMsg(`Pruned ${deleted} old non-journal cached rows older than 365 days.`);
              } catch (err) {
                onErrorMsg(String(err));
              }
            }}
          >
            Prune Cache (&gt;365d)
          </button>
        </div>
      </div>

      <div className="mp-card">
        <strong>Encrypted Backup</strong>
        <p className="mp-muted" style={{ fontSize: '12px', marginTop: '4px' }}>
          Protected with a passphrase so you can transfer watchlists and chart notes across devices. API keys are never included.
        </p>
        <div style={{ display: 'flex', gap: '8px', marginTop: '10px' }}>
          <input
            type="password"
            className="mp-input"
            placeholder="Passphrase (min 8 characters)"
            value={bundlePass}
            onChange={(e) => onChangeBundlePass(e.target.value)}
          />
          <button
            className="mp-btn"
            onClick={async () => {
              const env = await api.exportEncryptedBundle(bundlePass);
              onSetExportedBundleJson(JSON.stringify(env, null, 2));
            }}
          >
            Export Encrypted Backup
          </button>
        </div>
        {exportedBundleJson && (
          <textarea
            readOnly
            rows={5}
            className="mp-input"
            style={{ width: '100%', marginTop: '8px' }}
            value={exportedBundleJson}
          />
        )}
      </div>

      {diagnostics && (
        <div className="mp-card">
          <strong>Workspace Info</strong>
          <p className="mp-muted" style={{ marginTop: '6px' }}>
            Tracked symbols: {diagnostics.instrument_count} · Assistant model: {diagnostics.ollama_model}
          </p>
        </div>
      )}

      <div className="mp-card">
        <strong>Labs &amp; Feature Flags</strong>
        <div style={{ display: 'grid', gap: '8px', marginTop: '10px', fontSize: '13px' }}>
          <label style={{ display: 'flex', alignItems: 'center', gap: '8px', cursor: 'pointer' }}>
            <input type="checkbox" checked={labsBacktest} onChange={(e) => onSetLabsBacktest(e.target.checked)} />
            <span><code>labs.backtest</code> — Show Historical Walk-Forward Test in More / Labs</span>
          </label>
          <label style={{ display: 'flex', alignItems: 'center', gap: '8px', cursor: 'pointer' }}>
            <input type="checkbox" checked={labsSentiment} onChange={(e) => onSetLabsSentiment(e.target.checked)} />
            <span><code>labs.sentiment</code> — Show Market Sentiment &amp; Fear/Greed in More / Labs</span>
          </label>
          <label style={{ display: 'flex', alignItems: 'center', gap: '8px', opacity: 0.65 }}>
            <input type="checkbox" checked={false} disabled />
            <span><code>labs.paperTrading</code> — OFF (Analysis Only; order execution disabled)</span>
          </label>
        </div>
      </div>
    </div>
  );
}
