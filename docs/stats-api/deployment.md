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

The `upayan-api` ArgoCD application serves `https://api.upayan.dev` from its own namespace.
This repository owns the [workload manifests](../../k8s/apps/upayan-api/kustomization.yaml) on `main`.
The `upayanmazumder/cluster` repository holds only the Application, AppProject, and shared Image Updater registration.

The API workflow publishes a tested image and promotes the current release to the `main` image tag.
Image Updater resolves that tag and commits its digest to this repository's Kustomization as `noodle-cluster`.
It uses the account SSH credential `argocd/git-creds-noodle`.
The bot needs Write access and an explicit exception to `main` protection.
Human changes still require PRs and the `frontend`, `api-checks`, and `deployment` checks.
Changes confined to `k8s/` do not rebuild the API image. This prevents a digest-update loop.

Both Secret manifests remain SOPS-encrypted with the existing operator and cluster age recipients.
Use `sops k8s/apps/upayan-api/secrets.sops.yaml` or `sops k8s/apps/upayan-api/state-secrets.sops.yaml` for rotations.
Never commit a decrypted Secret or private age key.
ArgoCD uses the existing KSOPS generator and cluster decryption key.

Deployment CI validates encrypted values and renders resources without private keys.
Run the same checks locally with Python, PyYAML, kubectl, and kubeconform:

```sh
python3 scripts/check-deployment.py /tmp/upayan-api.yaml
kubeconform -strict -summary -ignore-missing-schemas /tmp/upayan-api.yaml
```

Publish the workload source before merging the cluster Application change.
The migration preserves resource names, the image digest, and persistent storage.

The manifests run at least 3 API replicas (HPA range 3–5), use shared Valkey state and ForwardAuth admission, and stage the store, API, autoscaler, and ingress through ArgoCD sync waves. The website remains on Vercel at `https://upayan.dev` with `API_URL=https://api.upayan.dev`. Point the PC reporter at that same API URL. The retired `upayan-v5` namespace does not serve the API.
