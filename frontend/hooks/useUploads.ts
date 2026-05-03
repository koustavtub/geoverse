'use client';

import { useState, useEffect, useCallback } from 'react';
import { listUploads } from '@/lib/api';
import type { Upload } from '@/lib/types';

export function useUploads(limit = 20) {
  const [uploads, setUploads] = useState<Upload[]>([]);
  const [page, setPage] = useState(1);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [hasMore, setHasMore] = useState(true);

  const fetch = useCallback(async (p: number) => {
    setLoading(true);
    try {
      const resp = await listUploads(p, limit);
      setUploads(prev => p === 1 ? resp.items : [...prev, ...resp.items]);
      setHasMore(resp.items.length === limit);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Failed to load uploads');
    } finally {
      setLoading(false);
    }
  }, [limit]);

  useEffect(() => { fetch(1); }, [fetch]);

  const loadMore = useCallback(() => {
    const next = page + 1;
    setPage(next);
    fetch(next);
  }, [page, fetch]);

  const refresh = useCallback(() => {
    setPage(1);
    fetch(1);
  }, [fetch]);

  return { uploads, loading, error, hasMore, loadMore, refresh };
}
