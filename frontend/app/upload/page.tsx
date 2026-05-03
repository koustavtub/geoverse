'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { UploadDropzone } from '@/components/UploadDropzone';

export default function UploadPage() {
  const router = useRouter();
  const [uploadId, setUploadId] = useState<string | null>(null);

  const handleSuccess = (id: string) => {
    setUploadId(id);
  };

  return (
    <div className="animate-fade-up">
      <div className="page-header">
        <h1 className="page-title">Upload File</h1>
        <p className="page-subtitle">
          Files are distributed to all configured cloud providers simultaneously
        </p>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 320px', gap: 24, alignItems: 'start' }}>
        {/* Upload zone */}
        <div className="card" style={{ padding: 32 }}>
          <UploadDropzone onSuccess={handleSuccess} />

          {uploadId && (
            <div style={{
              marginTop: 24, padding: 20, borderRadius: 10,
              background: 'rgba(79,158,255,0.05)', border: '1px solid rgba(79,158,255,0.2)',
            }}>
              <div style={{ fontSize: 13, color: 'var(--text-muted)', marginBottom: 8 }}>Upload ID</div>
              <div style={{ fontFamily: 'JetBrains Mono, monospace', fontSize: 13, color: 'var(--accent-blue)', marginBottom: 16 }}>
                {uploadId}
              </div>
              <button
                className="btn btn-primary btn-sm"
                onClick={() => router.push(`/status/${uploadId}`)}
                id="track-status-btn"
              >
                Track Status →
              </button>
            </div>
          )}
        </div>

        {/* Info panel */}
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
          <div className="card" style={{ padding: 20 }}>
            <div style={{ fontWeight: 600, marginBottom: 16, color: 'var(--text-primary)' }}>How it works</div>
            {[
              { icon: '1', title: 'Drop your file', desc: 'Select any file to upload' },
              { icon: '2', title: 'Idempotency check', desc: 'Duplicate uploads are deduplicated automatically' },
              { icon: '3', title: 'Kafka enqueue', desc: 'Job placed in upload queue' },
              { icon: '4', title: 'Multi-cloud upload', desc: 'Primary + backup providers upload in parallel' },
              { icon: '5', title: 'Reconciliation', desc: 'Drift detection verifies object presence' },
            ].map(step => (
              <div key={step.icon} style={{ display: 'flex', gap: 12, marginBottom: 14 }}>
                <div style={{
                  width: 24, height: 24, borderRadius: '50%',
                  background: 'rgba(79,158,255,0.15)', color: 'var(--accent-blue)',
                  display: 'flex', alignItems: 'center', justifyContent: 'center',
                  fontSize: 11, fontWeight: 700, flexShrink: 0,
                }}>
                  {step.icon}
                </div>
                <div>
                  <div style={{ fontSize: 13, fontWeight: 500, color: 'var(--text-primary)' }}>{step.title}</div>
                  <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>{step.desc}</div>
                </div>
              </div>
            ))}
          </div>

          <div className="card" style={{ padding: 20 }}>
            <div style={{ fontWeight: 600, marginBottom: 12, color: 'var(--text-primary)' }}>Active Providers</div>
            {[
              { name: 'AWS S3', cls: 'provider-aws', role: 'Primary' },
              { name: 'Azure Blob', cls: 'provider-azure', role: 'Backup' },
              { name: 'GCS', cls: 'provider-gcs', role: 'Backup' },
            ].map(p => (
              <div key={p.name} style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 10 }}>
                <span className={`provider-pill ${p.cls}`}>{p.name}</span>
                <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{p.role}</span>
              </div>
            ))}
            <div style={{ marginTop: 12, fontSize: 12, color: 'var(--text-muted)' }}>
              Configure providers in <a href="/settings" style={{ color: 'var(--accent-blue)' }}>Settings</a>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
