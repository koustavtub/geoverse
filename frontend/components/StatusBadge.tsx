'use client';

import type { UploadStatus } from '@/lib/types';

const CONFIG: Record<UploadStatus, { label: string; cls: string; dot: string }> = {
  queued:         { label: 'Queued',          cls: 'badge-queued',      dot: '#facc15' },
  processing:     { label: 'Processing',      cls: 'badge-processing',  dot: '#4f9eff' },
  success:        { label: 'Success',         cls: 'badge-success',     dot: '#4ade80' },
  partial_success:{ label: 'Partial',         cls: 'badge-partial',     dot: '#a78bfa' },
  failed:         { label: 'Failed',          cls: 'badge-failed',      dot: '#f87171' },
  dead_letter:    { label: 'Dead Letter',     cls: 'badge-dead_letter', dot: '#475569' },
};

interface Props {
  status: UploadStatus;
  pulse?: boolean;
}

export function StatusBadge({ status, pulse }: Props) {
  const cfg = CONFIG[status] ?? CONFIG.queued;
  return (
    <span className={`badge ${cfg.cls}`} style={{ position: 'relative' }}>
      {pulse && status === 'processing' && (
        <span style={{
          width: 6, height: 6, borderRadius: '50%', background: cfg.dot,
          display: 'inline-block', marginRight: 2,
          animation: 'pulse-ring 1.2s ease-out infinite',
        }} />
      )}
      <span style={{
        width: 6, height: 6, borderRadius: '50%',
        background: cfg.dot, display: 'inline-block',
      }} />
      {cfg.label}
    </span>
  );
}
