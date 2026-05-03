'use client';

import { useState, useEffect, useCallback, useRef } from 'react';
import { getUploadStatus } from '@/lib/api';
import type { UploadStatusResponse } from '@/lib/types';

const TERMINAL_STATUSES = new Set(['success', 'partial_success', 'failed', 'dead_letter']);

export function useUploadStatus(uploadId: string | null, pollIntervalMs = 2000) {
  const [data, setData] = useState<UploadStatusResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const intervalRef = useRef<NodeJS.Timeout | null>(null);

  const fetch = useCallback(async () => {
    if (!uploadId) return;
    try {
      const resp = await getUploadStatus(uploadId);
      setData(resp);
      if (TERMINAL_STATUSES.has(resp.status)) {
        if (intervalRef.current) clearInterval(intervalRef.current);
      }
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Failed to fetch status');
    }
  }, [uploadId]);

  useEffect(() => {
    if (!uploadId) return;
    setLoading(true);
    fetch().finally(() => setLoading(false));
    intervalRef.current = setInterval(fetch, pollIntervalMs);
    return () => {
      if (intervalRef.current) clearInterval(intervalRef.current);
    };
  }, [uploadId, fetch, pollIntervalMs]);

  return { data, error, loading };
}
