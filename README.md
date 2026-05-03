# 🌌 Geoverse

**Geoverse** is a high-performance, multi-cloud upload system designed for reliability, scalability, and deep observability. It allows users to orchestrate file uploads across multiple cloud providers (AWS, Azure, GCP) with built-in retry logic, circuit breaking, and real-time monitoring.

---

## 🏗 Project Structure

The project is organized as a monorepo containing the backend service, frontend interface, and infrastructure definitions.

```text
.
├── multicloud-upload/  # 🦀 Rust Backend (upload-service)
│   ├── src/            # Core logic, API handlers, and workers
│   └── Cargo.toml      # Backend dependencies
├── frontend/           # ⚛️ Next.js Frontend
│   ├── app/            # Application routes and pages
│   └── components/     # Reusable UI components
├── infra/              # 🐳 Local Infrastructure (Docker Compose)
│   ├── apisix/         # API Gateway configuration
│   ├── kafka/          # Message queue setup & initialization
│   └── otel/           # OpenTelemetry & Observability stack
└── k8s/                # ☸️ Kubernetes Manifests
    ├── apps/           # ArgoCD "App of Apps" root
    ├── infra/          # Infrastructure application definitions
    └── components/     # Raw K8s manifests for Postgres, Kafka, etc.
```

---

## 🚀 Getting Started

### Prerequisites

Ensure you have the following installed:
- [Docker & Docker Compose](https://www.docker.com/products/docker-desktop/)
- [Rust](https://rustup.rs/) (latest stable)
- [Node.js & npm](https://nodejs.org/) (v18+)

### 1. Spin up Infrastructure
Geoverse relies on several services (Postgres, Kafka, APISIX, Grafana). Start them all with Docker Compose:

```bash
cd infra
docker-compose up -d
```
*Wait for services to be healthy. This will automatically create Kafka topics and configure APISIX routes.*

### 2. Run the Backend
```bash
cd multicloud-upload
# Copy and configure your environment
cp .env.example .env 
cargo run
```
*The service will be available at `http://localhost:8080` (internally) and proxied via APISIX at `http://localhost:9081`.*

### 3. Run the Frontend
```bash
cd frontend
npm install
npm run dev
```
*Open `http://localhost:3000` in your browser.*

---

## 📊 Observability

Geoverse comes pre-configured with a full observability stack:
- **Grafana**: `http://localhost:3001` (Dashboards for metrics & traces)
- **Prometheus**: Metrics storage
- **Tempo**: Distributed tracing
- **Loki**: Log aggregation
- **APISIX Dashboard**: `http://localhost:9091` (Admin API)

---

## ☸️ Deployment (Kubernetes)

This project uses the **App of Apps** pattern for ArgoCD. To deploy:
1. Ensure ArgoCD is installed in your cluster.
2. Apply the root application:
   ```bash
   kubectl apply -f k8s/apps/infra-root.yaml
   ```
3. ArgoCD will automatically discover and sync all components defined in `k8s/infra/`.

---

## 🛠 Tech Stack

- **Backend**: Rust, Axum, SQLx, rdkafka, OpenTelemetry.
- **Frontend**: Next.js, TypeScript, Tailwind CSS.
- **Data**: PostgreSQL, Kafka, etcd.
- **Infra**: Docker Compose, Kubernetes, ArgoCD, APISIX.
- **Monitoring**: Prometheus, Grafana, Tempo, Loki.

---

## 📄 License
MIT
