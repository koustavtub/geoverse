// Shared TypeScript types for the multicloud upload service

export type UploadStatus =
  | 'queued'
  | 'processing'
  | 'partial_success'
  | 'success'
  | 'failed'
  | 'dead_letter';

export type Provider = 'aws' | 'azure' | 'gcs' | 'custom';
export type ProviderRole = 'primary' | 'backup';

export interface ProviderResult {
  provider: Provider;
  role: ProviderRole;
  success: boolean;
  error?: string;
  attempt: number;
  duration_ms: number;
  etag?: string;
  timestamp: string;
}

export interface Upload {
  upload_id: string;
  object_key: string;
  content_type: string;
  size_bytes: number;
  status: UploadStatus;
  attempt: number;
  created_at: string;
  completed_at?: string;
  idempotency_key?: string;
  provider_results?: ProviderResult[];
}

export interface UploadListResponse {
  items: Upload[];
  limit: number;
  offset: number;
}

export interface UploadStatusResponse extends Upload {
  provider_results: ProviderResult[];
}

export interface ProviderConfig {
  id: string;
  provider: Provider;
  role: ProviderRole;
  bucket: string;
  region?: string;
  endpoint?: string;
  enabled: boolean;
}

export interface LoginResponse {
  token: string;
  user_id: string;
  tenant_id: string;
  role: string;
}

export interface RequestUploadBody {
  object_key: string;
  content_type?: string;
  size_bytes: number;
  checksum_sha256?: string;
  data_base64: string;
  metadata?: Record<string, string>;
  idempotency_key?: string;
}

export interface RequestUploadResponse {
  upload_id: string;
  idempotency_key: string;
  status: UploadStatus;
  note?: string;
}

export interface Metrics {
  total_uploads: number;
  success_count: number;
  failed_count: number;
  partial_count: number;
  queued_count: number;
}
