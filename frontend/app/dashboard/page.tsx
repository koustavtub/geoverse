'use client';

import { useUploads } from '@/hooks/useUploads';
import { StatusBadge } from '@/components/StatusBadge';
import { formatBytes } from '@/lib/api';
import Link from 'next/link';
import type { UploadStatus } from '@/lib/types';

const METRIC_STATUSES: UploadStatus[] = ['queued', 'processing', 'success', 'partial_success', 'failed'];

export default function DashboardPage() {
  const { uploads, loading, refresh } = useUploads(50);

  const counts = METRIC_STATUSES.reduce<Record<string, number>>((acc, s) => {
    acc[s] = uploads.filter(u => u.status === s).length;
    return acc;
  }, { total: uploads.length });

  const successRate = uploads.length
    ? Math.round(((counts.success + counts.partial_success) / uploads.length) * 100)
    : 0;

  const metrics = [
    { label: 'Total Uploads', value: counts.total, sub: 'all time', color: 'var(--accent-blue)' },
    { label: 'Success Rate', value: `${successRate}%`, sub: `${counts.success} fully succeeded`, color: 'var(--accent-green)' },
    { label: 'Partial Success', value: counts.partial_success, sub: 'backup lagged', color: 'var(--accent-purple)' },
    { label: 'Failed', value: counts.failed, sub: `+ ${counts.queued} queued`, color: 'var(--accent-red)' },
  ];

  return (
    <div className="animate-fade-up">
      <div className="page-header" style={{ display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between' }}>
        <div>
          <h1 className="page-title">Dashboard</h1>
          <p className="page-subtitle">Real-time overview of your multi-cloud upload activity</p>
        </div>
        <div style={{ display: 'flex', gap: 10 }}>
          <button className="btn btn-secondary btn-sm" onClick={refresh} id="refresh-btn">
            ↻ Refresh
          </button>
          <Link href="/upload" className="btn btn-primary btn-sm" id="new-upload-btn">
            ⬆ New Upload
          </Link>
        </div>
      </div>

      {/* Metrics */}
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 16, marginBottom: 32 }}>
        {metrics.map(m => (
          <div key={m.label} className="card metric-card" style={{ position: 'relative', overflow: 'hidden' }}>
            <div style={{
              position: 'absolute', top: -20, right: -20,
              width: 80, height: 80, borderRadius: '50%',
              background: m.color, opacity: 0.08,
            }} />
            <div className="metric-label">{m.label}</div>
            <div className="metric-value" style={{ color: m.color }}>{m.value}</div>
            <div className="metric-sub">{m.sub}</div>
          </div>
        ))}
      </div>

      {/* Provider distribution */}
      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16, marginBottom: 32 }}>
        <div className="card" style={{ padding: 24 }}>
          <div style={{ fontWeight: 600, marginBottom: 20, color: 'var(--text-primary)' }}>Status Distribution</div>
          {METRIC_STATUSES.map(s => {
            const count = counts[s] ?? 0;
            const pct = counts.total ? Math.round((count / counts.total) * 100) : 0;
            return (
              <div key={s} style={{ display: 'flex', alignItems: 'center', gap: 12, marginBottom: 12 }}>
                <StatusBadge status={s} />
                <div className="progress" style={{ flex: 1 }}>
                  <div className="progress-bar" style={{ width: `${pct}%` }} />
                </div>
                <span style={{ fontSize: 13, color: 'var(--text-muted)', minWidth: 40, textAlign: 'right' }}>
                  {count}
                </span>
              </div>
            );
          })}
        </div>

        <div className="card" style={{ padding: 24 }}>
          <div style={{ fontWeight: 600, marginBottom: 20, color: 'var(--text-primary)' }}>Recent Activity</div>
          {loading && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
              {[...Array(5)].map((_, i) => (
                <div key={i} className="skeleton" style={{ height: 20, width: `${70 + i * 5}%` }} />
              ))}
            </div>
          )}
          {!loading && uploads.slice(0, 8).map(u => (
            <Link key={u.upload_id} href={`/status/${u.upload_id}`} style={{
              display: 'flex', alignItems: 'center', justifyContent: 'space-between',
              padding: '8px 0', borderBottom: '1px solid var(--border)',
              textDecoration: 'none', color: 'inherit',
              transition: 'color 0.15s',
            }}>
              <span style={{ fontSize: 13, color: 'var(--text-secondary)', maxWidth: 200, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                {u.object_key}
              </span>
              <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{formatBytes(u.size_bytes)}</span>
                <StatusBadge status={u.status} />
              </div>
            </Link>
          ))}
        </div>
      </div>

      {/* Upload table */}
      <div className="card" style={{ padding: 24 }}>
        <div style={{ fontWeight: 600, marginBottom: 20, color: 'var(--text-primary)' }}>All Uploads</div>
        {loading ? (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
            {[...Array(5)].map((_, i) => <div key={i} className="skeleton" style={{ height: 44 }} />)}
          </div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Object Key</th>
                  <th>Size</th>
                  <th>Status</th>
                  <th>Attempts</th>
                  <th>Created</th>
                  <th></th>
                </tr>
              </thead>
              <tbody>
                {uploads.map(u => (
                  <tr key={u.upload_id}>
                    <td style={{ fontFamily: 'JetBrains Mono, monospace', fontSize: 13, maxWidth: 280, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                      {u.object_key}
                    </td>
                    <td>{formatBytes(u.size_bytes)}</td>
                    <td><StatusBadge status={u.status} pulse /></td>
                    <td>{u.attempt}</td>
                    <td>{new Date(u.created_at).toLocaleString()}</td>
                    <td>
                      <Link href={`/status/${u.upload_id}`} className="btn btn-secondary btn-sm">
                        View
                      </Link>
                    </td>
                  </tr>
                ))}
                {uploads.length === 0 && (
                  <tr>
                    <td colSpan={6} style={{ textAlign: 'center', padding: 40, color: 'var(--text-muted)' }}>
                      No uploads yet — <Link href="/upload" style={{ color: 'var(--accent-blue)' }}>upload your first file</Link>
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
