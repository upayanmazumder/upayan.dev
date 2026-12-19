# Deploy and run
[Docs](../README.md) / [Stats API](../stats-api.md) / Deploy and run

## Deploy and check

```sh
cargo test
cargo run
# In another terminal:
curl -i http://127.0.0.1:8080/health
curl -i http://127.0.0.1:8080/api/stats
```

Distributed regression tests need an isolated Valkey/Redis (never production). Set `TEST_REDIS_URL` and run `cargo test --manifest-path api/Cargo.toml --locked -- --include-ignored` from the repository root. CI starts the pinned Valkey service and includes these tests on every API check. Each test uses its own key namespace.

Build the included Dockerfile from `api/` with `docker build -t upayan-stats-api .`. Supply environment variables at runtime. Do not copy `.env` into the image. The container listens on port 8080.

## Production

The API is deployed through the `upayan-api` ArgoCD application in its own namespace at `https://api.upayan.dev`. Manifests live in `upayanmazumder/cluster` under `k8s/apps/upayan-api`. The scale-out manifests require a replica-safe build: the API workflow can publish immutable `v6-<commit>` tags through `workflow_dispatch` on branch `v6`, without changing production's `latest` tag. The cluster pins the selected release instead of following `latest`.

The manifests run at least 3 API replicas (HPA range 3–5), use shared Valkey state and ForwardAuth admission, and stage the store, API, autoscaler, and ingress through ArgoCD sync waves. The website remains on Vercel at `https://upayan.dev` with `API_URL=https://api.upayan.dev`. Point the PC reporter at that same API URL. The retired `upayan-v5` namespace does not serve the API.
