'use client';

import { useUploads } from '@/hooks/useUploads';
import { StatusBadge } from '@/components/StatusBadge';
import { formatBytes } from '@/lib/api';
import Link from 'next/link';

export default function HistoryPage() {
  const { uploads, loading, hasMore, loadMore, refresh } = useUploads(20);

  return (
    <div className="animate-fade-up">
      <div className="page-header" style={{ display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between' }}>
        <div>
          <h1 className="page-title">Upload History</h1>
          <p className="page-subtitle">All uploads for your tenant</p>
        </div>
        <button className="btn btn-secondary btn-sm" onClick={refresh} id="history-refresh-btn">↻ Refresh</button>
      </div>

      <div className="card" style={{ padding: 24 }}>
        {loading && uploads.length === 0 ? (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
            {[...Array(8)].map((_, i) => <div key={i} className="skeleton" style={{ height: 50 }} />)}
          </div>
        ) : (
          <>
            <div className="table-wrap">
              <table>
                <thead>
                  <tr>
                    <th>Object Key</th>
                    <th>Type</th>
                    <th>Size</th>
                    <th>Status</th>
                    <th>Attempt</th>
                    <th>Created</th>
                    <th>Completed</th>
                    <th></th>
                  </tr>
                </thead>
                <tbody>
                  {uploads.map(u => (
                    <tr key={u.upload_id}>
                      <td style={{ fontFamily: 'JetBrains Mono, monospace', fontSize: 12, maxWidth: 250, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                        {u.object_key}
                      </td>
                      <td style={{ fontSize: 12 }}>{u.content_type}</td>
                      <td>{formatBytes(u.size_bytes)}</td>
                      <td><StatusBadge status={u.status} pulse /></td>
                      <td>{u.attempt}</td>
                      <td style={{ fontSize: 12 }}>{new Date(u.created_at).toLocaleString()}</td>
                      <td style={{ fontSize: 12 }}>
                        {u.completed_at ? new Date(u.completed_at).toLocaleString() : '—'}
                      </td>
                      <td>
                        <Link href={`/status/${u.upload_id}`} className="btn btn-secondary btn-sm">
                          View
                        </Link>
                      </td>
                    </tr>
                  ))}
                  {uploads.length === 0 && (
                    <tr>
                      <td colSpan={8} style={{ textAlign: 'center', padding: 40, color: 'var(--text-muted)' }}>
                        No uploads found. <Link href="/upload" style={{ color: 'var(--accent-blue)' }}>Start uploading!</Link>
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>

            {hasMore && (
              <div style={{ textAlign: 'center', marginTop: 20 }}>
                <button
                  className="btn btn-secondary"
                  onClick={loadMore}
                  disabled={loading}
                  id="load-more-btn"
                >
                  {loading ? 'Loading…' : 'Load More'}
                </button>
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}
