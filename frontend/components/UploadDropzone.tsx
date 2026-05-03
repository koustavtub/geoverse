'use client';

import { useRef, useState, DragEvent } from 'react';
import { formatBytes } from '@/lib/api';
import { useUpload } from '@/hooks/useUpload';

interface Props {
  onSuccess?: (uploadId: string) => void;
}

export function UploadDropzone({ onSuccess }: Props) {
  const [dragOver, setDragOver] = useState(false);
  const [selectedFile, setSelectedFile] = useState<File | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const { status, progress, error, upload, reset } = useUpload();

  const handleDrop = (e: DragEvent) => {
    e.preventDefault();
    setDragOver(false);
    const file = e.dataTransfer.files?.[0];
    if (file) setSelectedFile(file);
  };

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) setSelectedFile(file);
  };

  const handleUpload = async () => {
    if (!selectedFile) return;
    try {
      const result = await upload(selectedFile);
      onSuccess?.(result.upload_id);
    } catch {}
  };

  const handleReset = () => {
    setSelectedFile(null);
    if (inputRef.current) inputRef.current.value = '';
    reset();
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 20 }}>
      <div
        className={`dropzone ${dragOver ? 'drag-over' : ''}`}
        onDragOver={e => { e.preventDefault(); setDragOver(true); }}
        onDragLeave={() => setDragOver(false)}
        onDrop={handleDrop}
        onClick={() => !selectedFile && inputRef.current?.click()}
        id="upload-dropzone"
      >
        <input
          ref={inputRef}
          type="file"
          style={{ display: 'none' }}
          onChange={handleFileChange}
          id="upload-file-input"
        />

        {!selectedFile ? (
          <>
            <div style={{ fontSize: 48, marginBottom: 16 }}>☁️</div>
            <div className="dropzone-title">Drop your file here</div>
            <div className="dropzone-sub" style={{ marginBottom: 20 }}>
              or click to browse — any file type, up to 500 MB
            </div>
            <button className="btn btn-secondary btn-sm" type="button">
              Browse files
            </button>
          </>
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 12 }}>
            <div style={{ fontSize: 40 }}>📄</div>
            <div style={{ fontWeight: 600, color: 'var(--text-primary)' }}>{selectedFile.name}</div>
            <div style={{ fontSize: 13, color: 'var(--text-muted)' }}>
              {formatBytes(selectedFile.size)} · {selectedFile.type || 'unknown type'}
            </div>
            {status === 'idle' && (
              <button className="btn btn-secondary btn-sm" type="button" onClick={e => { e.stopPropagation(); handleReset(); }}>
                ✕ Remove
              </button>
            )}
          </div>
        )}
      </div>

      {/* Progress */}
      {status === 'uploading' && (
        <div>
          <div className="progress">
            <div className="progress-bar" style={{ width: `${progress}%` }} />
          </div>
          <div style={{ fontSize: 13, color: 'var(--text-muted)', marginTop: 8, textAlign: 'center' }}>
            {progress < 40 ? 'Reading file…' : 'Uploading…'} {progress}%
          </div>
        </div>
      )}

      {/* Error */}
      {status === 'error' && (
        <div style={{
          padding: '12px 16px', borderRadius: 8, background: 'rgba(248,113,113,0.1)',
          border: '1px solid rgba(248,113,113,0.3)', color: 'var(--accent-red)', fontSize: 14,
        }}>
          ⚠ {error}
        </div>
      )}

      {/* Success */}
      {status === 'done' && (
        <div style={{
          padding: '12px 16px', borderRadius: 8, background: 'rgba(74,222,128,0.1)',
          border: '1px solid rgba(74,222,128,0.3)', color: 'var(--accent-green)', fontSize: 14,
          display: 'flex', alignItems: 'center', justifyContent: 'space-between',
        }}>
          <span>✓ Upload queued successfully</span>
          <button className="btn btn-sm" style={{ color: 'var(--accent-green)' }} onClick={handleReset}>
            Upload another
          </button>
        </div>
      )}

      {/* Action button */}
      {status === 'idle' && selectedFile && (
        <button
          className="btn btn-primary"
          onClick={handleUpload}
          id="upload-submit-btn"
          style={{ alignSelf: 'flex-end' }}
        >
          <span>⬆</span> Upload to Cloud
        </button>
      )}
    </div>
  );
}
