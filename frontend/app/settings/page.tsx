'use client';

import { useState } from 'react';
import { createProviderConfig } from '@/lib/api';

const PROVIDERS = ['aws', 'azure', 'gcs', 'custom'] as const;
type ProviderType = typeof PROVIDERS[number];

const CRED_FIELDS: Record<ProviderType, { key: string; label: string; secret?: boolean }[]> = {
  aws:    [{ key: 'access_key_id', label: 'Access Key ID' }, { key: 'secret_access_key', label: 'Secret Access Key', secret: true }],
  azure:  [{ key: 'account_name', label: 'Account Name' }, { key: 'account_key', label: 'Account Key', secret: true }],
  gcs:    [{ key: 'service_account_json', label: 'Service Account JSON (base64)', secret: true }],
  custom: [{ key: 'api_key', label: 'API Key', secret: true }],
};

export default function SettingsPage() {
  const [provider, setProvider] = useState<ProviderType>('aws');
  const [role, setRole] = useState('primary');
  const [bucket, setBucket] = useState('');
  const [region, setRegion] = useState('');
  const [endpoint, setEndpoint] = useState('');
  const [creds, setCreds] = useState<Record<string, string>>({});
  const [saving, setSaving] = useState(false);
  const [msg, setMsg] = useState<{ type: 'success' | 'error'; text: string } | null>(null);

  const handleCred = (key: string, val: string) => setCreds(prev => ({ ...prev, [key]: val }));

  const handleSave = async () => {
    setSaving(true);
    setMsg(null);
    try {
      await createProviderConfig({ provider, role, credentials: creds, bucket, region: region || undefined, endpoint: endpoint || undefined });
      setMsg({ type: 'success', text: 'Provider config saved successfully!' });
      setBucket(''); setRegion(''); setEndpoint(''); setCreds({});
    } catch (e: unknown) {
      setMsg({ type: 'error', text: e instanceof Error ? e.message : 'Save failed' });
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="animate-fade-up">
      <div className="page-header">
        <h1 className="page-title">Settings</h1>
        <p className="page-subtitle">Configure cloud provider credentials for your tenant</p>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 320px', gap: 24, alignItems: 'start' }}>
        <div className="card" style={{ padding: 32 }}>
          <div style={{ fontWeight: 600, marginBottom: 24, color: 'var(--text-primary)' }}>Add Provider Configuration</div>

          {/* Provider selector */}
          <div style={{ marginBottom: 20 }}>
            <label className="label">Cloud Provider</label>
            <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
              {PROVIDERS.map(p => (
                <button
                  key={p}
                  type="button"
                  onClick={() => { setProvider(p); setCreds({}); }}
                  className={`btn btn-sm ${provider === p ? 'btn-primary' : 'btn-secondary'}`}
                  id={`provider-btn-${p}`}
                >
                  {p.toUpperCase()}
                </button>
              ))}
            </div>
          </div>

          {/* Role */}
          <div style={{ marginBottom: 20 }}>
            <label className="label">Role</label>
            <div style={{ display: 'flex', gap: 8 }}>
              {['primary', 'backup'].map(r => (
                <button
                  key={r}
                  type="button"
                  onClick={() => setRole(r)}
                  className={`btn btn-sm ${role === r ? 'btn-primary' : 'btn-secondary'}`}
                  id={`role-btn-${r}`}
                >
                  {r.charAt(0).toUpperCase() + r.slice(1)}
                </button>
              ))}
            </div>
          </div>

          {/* Bucket / endpoint */}
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16, marginBottom: 20 }}>
            <div>
              <label className="label" htmlFor="settings-bucket">Bucket / Container</label>
              <input id="settings-bucket" className="input" value={bucket} onChange={e => setBucket(e.target.value)} placeholder="my-bucket" />
            </div>
            <div>
              <label className="label" htmlFor="settings-region">Region (optional)</label>
              <input id="settings-region" className="input" value={region} onChange={e => setRegion(e.target.value)} placeholder="us-east-1" />
            </div>
          </div>

          {provider === 'custom' && (
            <div style={{ marginBottom: 20 }}>
              <label className="label" htmlFor="settings-endpoint">Endpoint URL</label>
              <input id="settings-endpoint" className="input" value={endpoint} onChange={e => setEndpoint(e.target.value)} placeholder="https://my-storage.example.com" />
            </div>
          )}

          {/* Credentials */}
          <div style={{ marginBottom: 24 }}>
            <div style={{ fontWeight: 500, fontSize: 13, color: 'var(--text-secondary)', marginBottom: 12 }}>Credentials</div>
            {CRED_FIELDS[provider].map(f => (
              <div key={f.key} style={{ marginBottom: 14 }}>
                <label className="label" htmlFor={`cred-${f.key}`}>{f.label}</label>
                <input
                  id={`cred-${f.key}`}
                  className="input"
                  type={f.secret ? 'password' : 'text'}
                  value={creds[f.key] ?? ''}
                  onChange={e => handleCred(f.key, e.target.value)}
                  placeholder={f.secret ? '••••••••' : f.label}
                />
              </div>
            ))}
          </div>

          {msg && (
            <div style={{
              padding: '12px 16px', borderRadius: 8, marginBottom: 16, fontSize: 14,
              background: msg.type === 'success' ? 'rgba(74,222,128,0.1)' : 'rgba(248,113,113,0.1)',
              border: `1px solid ${msg.type === 'success' ? 'rgba(74,222,128,0.3)' : 'rgba(248,113,113,0.3)'}`,
              color: msg.type === 'success' ? 'var(--accent-green)' : 'var(--accent-red)',
            }}>
              {msg.text}
            </div>
          )}

          <button
            className="btn btn-primary"
            onClick={handleSave}
            disabled={saving || !bucket}
            id="save-provider-btn"
          >
            {saving ? 'Saving…' : 'Save Configuration'}
          </button>
        </div>

        {/* Info */}
        <div className="card" style={{ padding: 24 }}>
          <div style={{ fontWeight: 600, marginBottom: 16, color: 'var(--text-primary)' }}>Credential Security</div>
          <div style={{ fontSize: 13, color: 'var(--text-secondary)', lineHeight: 1.6 }}>
            <p style={{ marginBottom: 12 }}>
              Credentials are encrypted with AES-256-GCM before being stored in the database.
            </p>
            <p style={{ marginBottom: 12 }}>
              Only the upload service (with the encryption key) can decrypt and use them.
            </p>
            <p>
              For production, store the encryption key in a secrets manager (Vault, AWS Secrets Manager, etc.).
            </p>
          </div>

          <div style={{ marginTop: 24, padding: 16, borderRadius: 8, background: 'rgba(167,139,250,0.08)', border: '1px solid rgba(167,139,250,0.2)' }}>
            <div style={{ fontSize: 12, color: 'var(--accent-purple)', fontWeight: 600, marginBottom: 8 }}>Primary vs Backup</div>
            <div style={{ fontSize: 12, color: 'var(--text-secondary)', lineHeight: 1.6 }}>
              <strong>Primary:</strong> Must succeed. If all primaries fail, the upload fails.
              <br /><br />
              <strong>Backup:</strong> Best-effort. If backup fails but primary succeeds, status is <em>partial_success</em>.
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
