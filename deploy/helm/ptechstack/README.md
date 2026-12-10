# Ptechstack Kubernetes Helm Chart (`v1.0.0`)

Deploy the full **Ptechstack Multi-AI Control Plane** on Kubernetes with high availability, autoscaling (`HorizontalPodAutoscaler`), non-root `securityContext`, PostgreSQL 16 persistence, and unified Ingress routing (`/api`, `/mcp`, `/`).

## Quick Install

```bash
helm upgrade --install ptechstack ./deploy/helm/ptechstack \
  --namespace ptechstack --create-namespace \
  --set postgres.password="strong-db-password" \
  --set auth.apiToken="strong-api-token" \
  --set ingress.enabled=true \
  --set ingress.host="ptechstack.your-company.com"
```

## Included Kubernetes Workloads
- `StatefulSet`: **PostgreSQL 16** with PersistentVolumeClaim & readiness probe
- `Deployment + HPA`: **Axum Team API (`ptechstack-api`)** with `/health` liveness/readiness probes
- `Deployment + HPA`: **Remote Cloud Workers (`ptechstack-worker`)** with PolicyEngine command guardrails
- `Deployment`: **HTTP MCP Server** & **7-Screen Web Dashboard**
- `Ingress`: Unified path-based routing (`/api` → API, `/mcp` → MCP, `/` → Dashboard)
