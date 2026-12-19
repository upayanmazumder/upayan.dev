# Multiple replicas
[Docs](../README.md) / [Stats API](../stats-api.md) / Multiple replicas

Set the same private `REDIS_URL` and `REDIS_NAMESPACE` on every replica. `REDIS_NAMESPACE` defaults to `upayan-v6`; use a distinct namespace for development and tests. Once the coordinator is configured, failures never fall back to per-process state.

- Provider response caches and their refresh leases are shared, so adding API replicas does not multiply Spotify, Discord, or contribution refreshes. OAuth access tokens remain private to each API process.
- Latest PC reports and replay watermarks are written atomically and retained for 7 days in the coordinator. Reports received by one pod are visible on every pod, including after API restarts. The report signing contract is unchanged.
- DevJourney cache entries, upstream budgets, cooldowns, and fetch leases are shared across replicas, with the same cache size limits. Uncached reads fail closed when the coordinator is unavailable.
- `GET /health` checks only the process. `GET /ready` also checks the configured coordinator and returns 503 when it is unavailable; use readiness, not liveness, to remove disconnected pods from service.
- `GET /internal/admit` is the internal Traefik ForwardAuth target. It spends one token from a shared global bucket (5 requests/second, burst 20), returning 204 when admitted, 429 with `Retry-After` when limited, and 503 on coordinator errors. Do not expose `/internal` through public ingress or allow arbitrary pods to call it.
- Readiness and admission each have a two-second total coordinator deadline, including connection-manager reconnection. A coordinator outage must not strand ingress auth calls while reconnect attempts run in the background.

The cluster deployment uses an authenticated Valkey with `noeviction`, AOF `appendfsync always`, and a persistent local-path volume. Memory exhaustion must reject writes rather than evict replay or budget keys. This is shared process state, not multi-node storage HA: the current cluster has one node, so a node outage still takes the service down. Persist and protect the coordinator independently of the API pods.

With no `REDIS_URL`, only standalone operation is supported: reports, caches, and quotas live in memory and clear on process restart. The internal admission endpoint returns 503 in standalone mode.
