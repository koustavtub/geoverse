import type {
  LoginResponse,
  Metrics,
  ProviderConfig,
  RequestUploadBody,
  RequestUploadResponse,
  Upload,
  UploadListResponse,
  UploadStatusResponse,
} from './types';

const BASE = process.env.NEXT_PUBLIC_API_URL ?? 'http://localhost:9080';

function getToken(): string {
  if (typeof window === 'undefined') return '';
  return localStorage.getItem('upload_token') ?? '';
}

async function apiFetch<T>(
  path: string,
  init?: RequestInit,
): Promise<T> {
  const token = getToken();
  const headers: HeadersInit = {
    'Content-Type': 'application/json',
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...(init?.headers ?? {}),
  };

  const resp = await fetch(`${BASE}${path}`, { ...init, headers });
  if (!resp.ok) {
    let msg = `HTTP ${resp.status}`;
    try { msg = (await resp.json()).error ?? msg; } catch {}
    throw new Error(msg);
  }
  return resp.json() as Promise<T>;
}

// ── Auth ──────────────────────────────────────────────────────────────────────

export async function login(email: string, password: string): Promise<LoginResponse> {
  const resp = await apiFetch<LoginResponse>('/auth/login', {
    method: 'POST',
    body: JSON.stringify({ email, password }),
  });
  localStorage.setItem('upload_token', resp.token);
  return resp;
}

export function logout() {
  localStorage.removeItem('upload_token');
}

export function isAuthenticated(): boolean {
  return !!getToken();
}

// ── Uploads ───────────────────────────────────────────────────────────────────

export async function requestUpload(
  body: RequestUploadBody,
): Promise<RequestUploadResponse> {
  return apiFetch<RequestUploadResponse>('/upload/v1/request', {
    method: 'POST',
    body: JSON.stringify(body),
  });
}

export async function getUploadStatus(uploadId: string): Promise<UploadStatusResponse> {
  return apiFetch<UploadStatusResponse>(`/upload/v1/status/${uploadId}`);
}

export async function listUploads(
  page = 1,
  limit = 20,
): Promise<UploadListResponse> {
  return apiFetch<UploadListResponse>(
    `/upload/v1/uploads?page=${page}&limit=${limit}`,
  );
}

// ── Admin ─────────────────────────────────────────────────────────────────────

export async function createTenant(body: {
  name: string;
  slug: string;
  plan?: string;
  admin_email: string;
  admin_password: string;
}) {
  return apiFetch('/admin/tenants', { method: 'POST', body: JSON.stringify(body) });
}

export async function createProviderConfig(body: {
  provider: string;
  role: string;
  credentials: Record<string, string>;
  bucket: string;
  region?: string;
  endpoint?: string;
}) {
  return apiFetch('/admin/provider-configs', { method: 'POST', body: JSON.stringify(body) });
}

// ── Client-side helpers ───────────────────────────────────────────────────────

export async function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = reader.result as string;
      resolve(result.split(',')[1]); // strip data URL prefix
    };
    reader.onerror = reject;
    reader.readAsDataURL(file);
  });
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 ** 2) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${ms}ms`;
  return `${(ms / 1000).toFixed(1)}s`;
}
