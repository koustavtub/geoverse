-- migrations/20240101000001_initial.sql

CREATE EXTENSION IF NOT EXISTS "pgcrypto";
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- ─── Enums ────────────────────────────────────────────────────────────────────

CREATE TYPE tenant_plan   AS ENUM ('free', 'pro', 'enterprise');
CREATE TYPE tenant_status AS ENUM ('active', 'suspended', 'deleted');
CREATE TYPE upload_status AS ENUM ('queued', 'processing', 'partial_success', 'success', 'failed', 'dead_letter');

-- ─── Tenants ──────────────────────────────────────────────────────────────────

CREATE TABLE tenants (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL,
    slug        TEXT NOT NULL UNIQUE,
    plan        tenant_plan   NOT NULL DEFAULT 'free',
    status      tenant_status NOT NULL DEFAULT 'active',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_tenants_slug   ON tenants (slug);
CREATE INDEX idx_tenants_status ON tenants (status);

-- ─── Users ────────────────────────────────────────────────────────────────────

CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id     UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL DEFAULT 'member',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_users_tenant  ON users (tenant_id);
CREATE INDEX idx_users_email   ON users (email);

-- ─── Provider configs ─────────────────────────────────────────────────────────

CREATE TABLE provider_configs (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    provider    TEXT NOT NULL,          -- aws | azure | gcs | custom
    role        TEXT NOT NULL,          -- primary | backup
    credentials JSONB NOT NULL,         -- encrypted application-side
    bucket      TEXT NOT NULL,
    region      TEXT,
    endpoint    TEXT,
    enabled     BOOLEAN NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, provider)
);

CREATE INDEX idx_provider_configs_tenant ON provider_configs (tenant_id);

-- ─── Upload records ───────────────────────────────────────────────────────────

CREATE TABLE upload_records (
    id               UUID PRIMARY KEY,
    idempotency_key  TEXT NOT NULL UNIQUE,
    tenant_id        UUID NOT NULL REFERENCES tenants(id),
    object_key       TEXT NOT NULL,
    content_type     TEXT NOT NULL DEFAULT 'application/octet-stream',
    size_bytes       BIGINT NOT NULL,
    checksum_sha256  TEXT NOT NULL,
    status           upload_status NOT NULL DEFAULT 'queued',
    provider_results JSONB NOT NULL DEFAULT '[]',
    metadata         JSONB NOT NULL DEFAULT '{}',
    attempt          INT NOT NULL DEFAULT 0,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at     TIMESTAMPTZ
);

CREATE INDEX idx_upload_records_tenant      ON upload_records (tenant_id, created_at DESC);
CREATE INDEX idx_upload_records_status      ON upload_records (status);
CREATE INDEX idx_upload_records_idempotency ON upload_records (idempotency_key);
CREATE INDEX idx_upload_records_reconcile   ON upload_records (status, completed_at)
    WHERE status IN ('success', 'partial_success');

-- ─── Trigger: updated_at ──────────────────────────────────────────────────────

CREATE OR REPLACE FUNCTION touch_updated_at()
RETURNS TRIGGER AS $$
BEGIN NEW.updated_at = now(); RETURN NEW; END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_tenants_updated_at   BEFORE UPDATE ON tenants         FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
CREATE TRIGGER trg_users_updated_at     BEFORE UPDATE ON users           FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
CREATE TRIGGER trg_providers_updated_at BEFORE UPDATE ON provider_configs FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
CREATE TRIGGER trg_uploads_updated_at   BEFORE UPDATE ON upload_records  FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
