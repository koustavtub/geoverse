#!/bin/sh
# Configure APISIX routes via Admin API after startup.
# Runs once as an init container.

ADMIN="http://apisix:9091/apisix/admin"
KEY="edd1c9f034335f136f87ad84b625c8f1"
UPSTREAM="http://host.docker.internal:8080"

sleep 3  # give admin API a moment

# ── Upstream ─────────────────────────────────────────────────────────────────
curl -sf -X PUT "$ADMIN/upstreams/1" \
  -H "X-API-KEY: $KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "1",
    "type": "roundrobin",
    "nodes": {"host.docker.internal:8080": 1},
    "scheme": "http",
    "pass_host": "pass"
  }'

# ── Health (public) ───────────────────────────────────────────────────────────
curl -sf -X PUT "$ADMIN/routes/1" \
  -H "X-API-KEY: $KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "1",
    "uri": "/health",
    "methods": ["GET"],
    "upstream_id": "1",
    "plugins": {
      "prometheus": {},
      "cors": {}
    }
  }'

# ── Auth login (public) ───────────────────────────────────────────────────────
curl -sf -X PUT "$ADMIN/routes/2" \
  -H "X-API-KEY: $KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "2",
    "uri": "/auth/login",
    "methods": ["POST"],
    "upstream_id": "1",
    "plugins": {
      "cors": {},
      "rate-limiting": {"count": 20, "time_window": 60, "rejected_code": 429},
      "request-id": {}
    }
  }'

# ── Upload request (authenticated) ──────────────────────────────────────────
curl -sf -X PUT "$ADMIN/routes/3" \
  -H "X-API-KEY: $KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "3",
    "uri": "/upload/v1/request",
    "methods": ["POST"],
    "upstream_id": "1",
    "plugins": {
      "cors": {},
      "rate-limiting": {"count": 100, "time_window": 60, "rejected_code": 429},
      "request-id": {},
      "opentelemetry": {"sampler": {"name": "always_on"}},
      "prometheus": {}
    }
  }'

# ── Upload status (authenticated) ────────────────────────────────────────────
curl -sf -X PUT "$ADMIN/routes/4" \
  -H "X-API-KEY: $KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "4",
    "uri": "/upload/v1/status/*",
    "methods": ["GET"],
    "upstream_id": "1",
    "plugins": {
      "cors": {},
      "request-id": {},
      "prometheus": {}
    }
  }'

# ── Upload list (authenticated) ──────────────────────────────────────────────
curl -sf -X PUT "$ADMIN/routes/5" \
  -H "X-API-KEY: $KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "5",
    "uri": "/upload/v1/uploads",
    "methods": ["GET"],
    "upstream_id": "1",
    "plugins": {
      "cors": {},
      "request-id": {},
      "prometheus": {}
    }
  }'

# ── Admin routes (rate-limited, no jwt for bootstrap) ────────────────────────
curl -sf -X PUT "$ADMIN/routes/6" \
  -H "X-API-KEY: $KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "6",
    "uri": "/admin/*",
    "methods": ["POST", "GET", "PUT", "DELETE"],
    "upstream_id": "1",
    "plugins": {
      "rate-limiting": {"count": 30, "time_window": 60, "rejected_code": 429},
      "cors": {},
      "prometheus": {}
    }
  }'

echo "APISIX routes configured."
