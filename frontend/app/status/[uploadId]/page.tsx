'use client';

import { use } from 'react';
import { useUploadStatus } from '@/hooks/useUploadStatus';
import { StatusBadge } from '@/components/StatusBadge';
import { formatBytes, formatDuration } from '@/lib/api';
import Link from 'next/link';

export default function StatusPage({ params }: { params: Promise<{ uploadId: string }> }) {
  const { uploadId } = use(params);
  const { data, error, loading } = useUploadStatus(uploadId);

  if (loading && !data) {
    return (
      <div className="animate-fade-up">
        <div className="page-header">
          <h1 className="page-title">Upload Status</h1>
        </div>
        <div className="card" style={{ padding: 48, textAlign: 'center' }}>
          <div className="animate-spin" style={{ fontSize: 32, display: 'inline-block', marginBottom: 16 }}>⟳</div>
          <div style={{ color: 'var(--text-secondary)' }}>Loading status…</div>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="animate-fade-up">
        <div className="page-header"><h1 className="page-title">Upload Status</h1></div>
        <div className="card" style={{ padding: 32, textAlign: 'center', color: 'var(--accent-red)' }}>
          ⚠ {error}
        </div>
      </div>
    );
  }

  if (!data) return null;

  const duration = data.completed_at
    ? new Date(data.completed_at).getTime() - new Date(data.created_at).getTime()
    : null;

  return (
    <div className="animate-fade-up">
      <div className="page-header" style={{ display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between' }}>
        <div>
          <h1 className="page-title">Upload Status</h1>
          <p className="page-subtitle" style={{ fontFamily: 'JetBrains Mono, monospace', fontSize: 13 }}>
            {uploadId}
          </p>
        </div>
        <Link href="/dashboard" className="btn btn-secondary btn-sm">← Back</Link>
      </div>

      {/* Overview card */}
      <div className="card" style={{ padding: 28, marginBottom: 24 }}>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 24 }}>
          <div>
            <div className="metric-label">Status</div>
            <div style={{ marginTop: 8 }}><StatusBadge status={data.status} pulse /></div>
          </div>
          <div>
            <div className="metric-label">Object Key</div>
            <div style={{ marginTop: 8, fontSize: 14, fontFamily: 'JetBrains Mono, monospace', color: 'var(--text-primary)' }}>
              {data.object_key}
            </div>
          </div>
          <div>
            <div className="metric-label">File Size</div>
            <div style={{ marginTop: 8, fontSize: 20, fontWeight: 700, color: 'var(--text-primary)' }}>
              {formatBytes(data.size_bytes)}
            </div>
          </div>
          <div>
            <div className="metric-label">Duration</div>
            <div style={{ marginTop: 8, fontSize: 20, fontWeight: 700, color: 'var(--text-primary)' }}>
              {duration != null ? formatDuration(duration) : '—'}
            </div>
          </div>
        </div>

        <div style={{ marginTop: 24, paddingTop: 20, borderTop: '1px solid var(--border)', display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 16 }}>
          <div>
            <div className="metric-label">Content Type</div>
            <div style={{ marginTop: 4, fontSize: 13, color: 'var(--text-secondary)' }}>{data.content_type}</div>
          </div>
          <div>
            <div className="metric-label">Attempts</div>
            <div style={{ marginTop: 4, fontSize: 13, color: 'var(--text-secondary)' }}>{data.attempt}</div>
          </div>
          <div>
            <div className="metric-label">Created</div>
            <div style={{ marginTop: 4, fontSize: 13, color: 'var(--text-secondary)' }}>
              {new Date(data.created_at).toLocaleString()}
            </div>
          </div>
        </div>
      </div>

      {/* Provider results */}
      <div className="card" style={{ padding: 28 }}>
        <div style={{ fontWeight: 600, marginBottom: 20, color: 'var(--text-primary)' }}>
          Provider Results ({data.provider_results.length})
        </div>

        {data.provider_results.length === 0 ? (
          <div style={{ textAlign: 'center', padding: 40, color: 'var(--text-muted)' }}>
            {['queued', 'processing'].includes(data.status)
              ? '⏳ Awaiting upload worker…'
              : 'No provider results recorded.'}
          </div>
        ) : (
          <div style={{ display: 'grid', gap: 12 }}>
            {data.provider_results.map((r, i) => (
              <div key={i} className="card" style={{
                padding: '16px 20px',
                background: r.success ? 'rgba(74,222,128,0.04)' : 'rgba(248,113,113,0.04)',
                border: `1px solid ${r.success ? 'rgba(74,222,128,0.15)' : 'rgba(248,113,113,0.15)'}`,
                display: 'flex', alignItems: 'center', gap: 16,
              }}>
                <span className={`provider-pill provider-${r.provider}`}>{r.provider.toUpperCase()}</span>
                <span style={{
                  fontSize: 11, padding: '2px 8px', borderRadius: 4,
                  background: 'var(--bg-secondary)', color: 'var(--text-muted)',
                }}>
                  {r.role}
                </span>
                <span style={{ fontSize: 20 }}>{r.success ? '✓' : '✗'}</span>
                <div style={{ flex: 1 }}>
                  {r.error && <div style={{ fontSize: 13, color: 'var(--accent-red)' }}>{r.error}</div>}
                  {r.etag && <div style={{ fontSize: 12, fontFamily: 'JetBrains Mono, monospace', color: 'var(--text-muted)' }}>ETag: {r.etag}</div>}
                </div>
                <div style={{ textAlign: 'right' }}>
                  <div style={{ fontSize: 13, color: 'var(--text-muted)' }}>{formatDuration(r.duration_ms)}</div>
                  <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>attempt #{r.attempt}</div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
