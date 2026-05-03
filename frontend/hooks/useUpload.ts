'use client';

import { useState, useCallback } from 'react';
import { fileToBase64, requestUpload } from '@/lib/api';
import type { RequestUploadResponse } from '@/lib/types';

interface UploadState {
  status: 'idle' | 'uploading' | 'done' | 'error';
  progress: number;
  result?: RequestUploadResponse;
  error?: string;
}

export function useUpload() {
  const [state, setState] = useState<UploadState>({
    status: 'idle',
    progress: 0,
  });

  const upload = useCallback(async (file: File, metadata?: Record<string, string>) => {
    setState({ status: 'uploading', progress: 10 });
    try {
      const data_base64 = await fileToBase64(file);
      setState(s => ({ ...s, progress: 40 }));

      const result = await requestUpload({
        object_key: file.name,
        content_type: file.type || 'application/octet-stream',
        size_bytes: file.size,
        data_base64,
        metadata,
      });

      setState({ status: 'done', progress: 100, result });
      return result;
    } catch (err: unknown) {
      const error = err instanceof Error ? err.message : 'Upload failed';
      setState({ status: 'error', progress: 0, error });
      throw err;
    }
  }, []);

  const reset = useCallback(() => {
    setState({ status: 'idle', progress: 0 });
  }, []);

  return { ...state, upload, reset };
}
