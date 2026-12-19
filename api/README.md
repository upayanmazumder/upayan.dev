# Website stats API

This standalone Rust service reads Spotify Web API data and Discord presence through Lanyard. It also accepts signed Linux PC health reports, proxies DevJourney GitHub contents, and serves the GitHub contribution calendar.

## Plan and scope

1. Serve Spotify playback and Discord presence with isolated provider clients.
2. Serve current Spotify playback, recent tracks, and top artists and tracks for three time ranges. Serve Discord status, public user details, active clients, activities, and linked Spotify presence.
3. Keep credentials on the server. Limit public output to display fields. Cache Spotify playback and recent tracks for 10 seconds, Spotify top items for 1 hour (5 minutes after a failed range), Discord for 15 seconds, and GitHub contributions for 6 hours.
4. Return each provider independently. Do not hide failed provider requests as an offline or empty state.
5. Accept only the selected PC health metrics through signed reports. Run the Linux client from a timer, not a resident daemon.
6. Preserve the previous website's `/devjourney?path=...` contract.

Spotify does not provide a lifetime play count through these endpoints. Top items are affinity rankings, not play counts. Recent tracks exclude podcast episodes. Lanyard provides current presence, not a historical Discord activity total. The API does not expose private Spotify profile fields, device names, Discord session IDs, or Lanyard KV values.

## Setup

Install Rust 1.97 or later. Copy `.env.example` to `.env` inside `api/`. Configure Spotify, Discord, GitHub contributions, or PC reporting. Start the service from `api/`:

```sh
cargo run
```

Check `http://127.0.0.1:8080/health` and `http://127.0.0.1:8080/api/stats`. Keep `.env` private. Bind to loopback by default. Use a TLS reverse proxy for public access. Set `BIND_HOST=0.0.0.0` only when the deployment needs it. Set `CORS_ORIGIN` to the exact website origin for direct browser requests. Server-side website requests do not need CORS.

### Multiple API replicas

Set the same private `REDIS_URL` and `REDIS_NAMESPACE` on every replica. `REDIS_NAMESPACE` defaults to `upayan-v6`; use a distinct namespace for development and tests. Once the coordinator is configured, failures never fall back to per-process state.

- Provider response caches and their refresh leases are shared, so adding API replicas does not multiply Spotify, Discord, or contribution refreshes. OAuth access tokens remain private to each API process.
- Latest PC reports and replay watermarks are written atomically and retained for 7 days in the coordinator. Reports received by one pod are visible on every pod, including after API restarts. The report signing contract is unchanged.
- DevJourney cache entries, upstream budgets, cooldowns, and fetch leases are shared across replicas, with the same cache size limits. Uncached reads fail closed when the coordinator is unavailable.
- `GET /health` checks only the process. `GET /ready` also checks the configured coordinator and returns 503 when it is unavailable; use readiness, not liveness, to remove disconnected pods from service.
- `GET /internal/admit` is the internal Traefik ForwardAuth target. It spends one token from a shared global bucket (5 requests/second, burst 20), returning 204 when admitted, 429 with `Retry-After` when limited, and 503 on coordinator errors. Do not expose `/internal` through public ingress or allow arbitrary pods to call it.
- Readiness and admission each have a two-second total coordinator deadline, including connection-manager reconnection. A coordinator outage must not strand ingress auth calls while reconnect attempts run in the background.

The cluster deployment uses an authenticated Valkey with `noeviction`, AOF `appendfsync always`, and a persistent local-path volume. Memory exhaustion must reject writes rather than evict replay or budget keys. This is shared process state, not multi-node storage HA: the current cluster has one node, so a node outage still takes the service down. Persist and protect the coordinator independently of the API pods.

With no `REDIS_URL`, only standalone operation is supported: reports, caches, and quotas live in memory and clear on process restart. The internal admission endpoint returns 503 in standalone mode.

### Spotify credentials

Create an app in the [Spotify dashboard](https://developer.spotify.com/dashboard). Authorize your own account with the [authorization code flow](https://developer.spotify.com/documentation/web-api/tutorials/code-flow). Request `user-read-currently-playing user-read-playback-state user-read-recently-played user-top-read` scopes. Exchange the authorization code for a refresh token. Set `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET`, and `SPOTIFY_REFRESH_TOKEN`. Keep the token and secret server-side. Spotify can limit access to approved users in development mode. Reauthorize when scopes change.

### Discord presence

Set `DISCORD_USER_ID` to your Discord user ID. Join the [Lanyard server](https://github.com/Phineas/lanyard#readme) with that account. Lanyard must monitor the account. Invisible presence can appear offline. Spotify data in Discord depends on account linking and presence settings. The Spotify Web API and Lanyard Spotify views can differ. The existing bot credentials in `.env` are not required by this service.

### PC health reporter

The Linux client reads CPU, memory, uptime, and root disk use. It sends one signed report and exits. Zed activity is optional. The client sends no editor data unless you set `ZED_PUBLIC_WORKSPACES`.

Set `SIGNING_KEY` on the server and client to the same random value of at least 32 bytes. The existing `SIGNING_KEY` in your `api/.env` can serve this purpose. Set `PC_ID` on both sides, or use the default `main`. The client takes `API_URL` as the server base URL. It defaults to `http://127.0.0.1:8080`. Use HTTPS for remote reports. Do not publish the signing key or send it in a request body.

From `api/client/`, build the client. Supply the same environment values as the server before you run one report:

```sh
cargo build --release
./target/release/pc-report-client
```

For periodic reports on the PC, install the binary at `~/.local/bin/pc-report-client`. Save `API_URL`, `PC_ID`, and `SIGNING_KEY` in `~/.config/upayan-pc.env` with mode 0600. Create these user units:

```ini
# ~/.config/systemd/user/upayan-pc.service
[Unit]
Description=Send PC health to upayan.dev
[Service]
Type=oneshot
EnvironmentFile=%h/.config/upayan-pc.env
ExecStart=%h/.local/bin/pc-report-client
```

```ini
# ~/.config/systemd/user/upayan-pc.timer
[Unit]
Description=Send PC health and Zed activity every 10 seconds
[Timer]
OnBootSec=10s
OnUnitActiveSec=10s
Unit=upayan-pc.service
[Install]
WantedBy=timers.target
```

After a change to the client, run `api/client/install.sh`. It builds with `--locked` and replaces `~/.local/bin/pc-report-client` in one step, so the timer never starts a half-written binary. Then run `systemctl --user daemon-reload`, then `systemctl --user enable --now upayan-pc.timer`. With `REDIS_URL`, reports and replay watermarks survive API restarts in the shared coordinator; standalone mode holds only the latest report in memory. `online` becomes false after 45 seconds without a report. Signatures cover the timestamp, PC ID, and exact JSON body. The server rejects stale or repeated timestamps across all replicas. Synchronize the PC clock. Do not expose port 8080 without a TLS proxy.

To publish Zed activity, set `ZED_PUBLIC_WORKSPACES` in the client environment. Give it an absolute directory. The directory covers itself and every workspace below it. Separate multiple directories with colons. For example, set `ZED_PUBLIC_WORKSPACES=/home/user/dev/personal` in `~/.config/upayan-pc.env`.

Choose only workspaces whose file names can appear on a public website. The client reads Zed's local SQLite database in read-only mode. It sends the workspace name, active file name, session seconds, and GitHub repository slug when available. It never sends full paths or file contents. It excludes hidden files. Keep the allowlist unset to keep file names private.

The database format is private to Zed and can change. The client reports the last selected allowlisted workspace while the Zed process runs, even when the screen is locked or Zed is in the background. A workspace timestamp does not measure keyboard activity. When Zed closes, the client retains the last session with `is_active: false`. It also retains that session when the latest workspace is remote or not allowed. Remote workspaces are never reported. A local allowed workspace with no saved file tab is reported with a generic label: "Reviewing changes" for a git diff, "Previewing markdown" for a markdown preview, and "Browsing project" otherwise. Terminal and agent panels are not tabs, so focus there keeps the last open file.

The timer measures the interval since its first observation of a session. A file or workspace change does not reset the interval. An observation gap over five minutes starts a new session. The client stores the observation in `~/.local/state/upayan-pc/zed.json` with restricted permissions.

### DevJourney proxy

`GET /devjourney` and `GET /devjourney?path=folder%2Ffile.md` preserve the previous website's response shape. The API returns the GitHub contents object or directory array without an envelope. Set `DEVJOURNEY_REPO_OWNER` and `DEVJOURNEY_REPO_NAME` only if the defaults differ. A dedicated `DEVJOURNEY_GITHUB_TOKEN` can increase the rate limit. Do not configure a token that can read private repository content. The public proxy makes every allowed file in that repository accessible to visitors. The proxy rejects traversal and returns fixed error text without upstream response bodies.

The Rust proxy enforces its own upstream quota controls; the website's cache is not a security boundary:

- Successful contents reads are cached for 1 hour. Failures, including missing paths, are cached for 30 seconds. The cache holds at most 64 paths and 16 MiB of response bodies; each upstream response is still limited to 4 MiB.
- Cache misses are serialized, and concurrent reads of the same path reuse the first result. At most 16 requests per API replica can be fetching or waiting for a fetch; excess misses return 503 with `Retry-After: 1`. Shared-mode waiters also have a bounded deadline. Fresh cached contents do not wait for this queue.
- All paths share a rolling 1-hour upstream budget: 30 calls without `DEVJOURNEY_GITHUB_TOKEN`, or 300 with it. Rejected paths and cache hits spend no quota. Every attempted upstream call counts, including errors and requests whose caller disconnects. Exhausting the budget returns 429 with `Retry-After`; cached contents remain available.
- GitHub 403/429 responses pause all further cache misses for at least 60 seconds. A longer `Retry-After` or an exhausted `X-RateLimit-Reset` extends the pause. An otherwise successful response that exhausts GitHub quota also starts that pause. Other upstream failures except 404 pause misses for 30 seconds. During a pause, uncached reads return 503 with the remaining `Retry-After`, without calling GitHub.

With `REDIS_URL`, these budgets, cache entries, and cooldowns are cluster-wide and survive API restarts. Without it they are per process and reset on restart. Sharing a GitHub token or egress IP with other services still requires accounting for those consumers separately. Ingress admission bounds traffic before it reaches upstream providers; it is separate from the much smaller upstream cache-miss budget. A visitor can exhaust this route's deliberately small miss budget, but cannot multiply it by selecting different API replicas.

#### Push-driven invalidation

Set `DEVJOURNEY_WEBHOOK_SECRET` to a separate random secret of at least 32 bytes on every API replica. Do not reuse the PC signing key or a GitHub token. Without this setting, the webhook returns 503 and normal cache expiry remains available.

After deploying the API:

1. Keep the production ingress's existing `/devjourney` prefix route and admission controls.
2. Open **Settings → Webhooks → Add webhook** in the configured DevJourney repository.
3. Set the payload URL to `https://api.upayan.dev/devjourney/webhook`.
4. Select `application/json` as the content type.
5. Enter the same value as `DEVJOURNEY_WEBHOOK_SECRET` in the secret field.
6. Keep SSL verification enabled.
7. Select only **Just the push event**.
8. Save the webhook and check that its initial `ping` delivery returns 204.
9. Push to the default branch and refresh the website.

The handler verifies `X-Hub-Signature-256` against the original request bytes using constant-time HMAC-SHA256 verification. It checks the configured repository and the push payload's default branch. Other branches, deleted branches, and unsupported events do not invalidate contents.

An accepted push clears all cached directories, files, and missing-path responses for that repository. Redis performs the removal atomically across replicas and revokes the active fetch lease. Standalone mode advances a cache generation. An already-running read can finish with its original response, but cannot restore invalidated contents. Refreshes still read GitHub's current default branch rather than a commit supplied by the event.

Invalidation never resets upstream request counts, cooldowns, fencing sequences, ingress limits, or another repository's cache. At most 1024 authenticated payload digests are retained for up to 24 hours. Duplicate payloads inside that retained window do not clear newly refreshed contents.

The endpoint accepts bodies up to 1 MiB. It returns 204 for accepted pushes, duplicates, and valid pings, 202 for ignored events, 401 for invalid signatures, 400 for malformed payloads, and 403 for a different repository. Larger bodies return 413. A coordinator failure returns 503 without local invalidation or fallback. Monitor GitHub's recent deliveries and redeliver failed events after recovery. Normal cache expiry remains the fallback for missed or oversized deliveries.

References: [GitHub signature validation](https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries), [webhook delivery practices](https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks), and [failed deliveries](https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries).

### GitHub contributions

Create a GitHub classic token with the `read:user` scope. Set `GITHUB_TOKEN` to that token. Set `GITHUB_USER` only if the login differs from `upayanmazumder`. The service queries the GraphQL `contributionsCollection` for the last year.

Private contributions count only when the profile setting allows them. On GitHub, open your profile, select **Contribution settings**, and enable **Private contributions**. The counts then include private work. The response contains dates, counts, and levels only. It never contains repository names.

The service caches a successful calendar for 6 hours. Concurrent requests share one upstream call. A failed request is cached for 60 seconds so that a GitHub outage does not cause repeated calls.

`GET /api/github/contributions` returns:

```json
{"user":"upayanmazumder","total":1234,"weeks":[{"days":[{"date":"2025-10-12","count":3,"level":2}]}],"fetched_at":"2026-10-13T10:00:00Z"}
```

`weeks` is oldest first. Each week runs Sunday to Saturday. The first and last week can be partial. `level` is 0 to 4 and follows GitHub's quartiles. `fetched_at` is the UTC time of the upstream request. Without `GITHUB_TOKEN` the route returns 503 with `{"error":"github contributions not configured"}`. A GitHub request failure or a GraphQL error returns 502 with a fixed error message.

## Routes

| Route | Response |
| --- | --- |
| `GET /health` | `{ "status": "ok" }`. Process health, not provider availability. |
| `GET /api/stats` | `{ "spotify": ..., "discord": ..., "pc": ..., "errors": { "spotify": null, "discord": null }, "timestamp": 0 }`. Timestamp uses Unix seconds. |
| `GET /api/stats/spotify` | `{ "data": ..., "error": null }` on success. |
| `GET /api/stats/discord` | `{ "data": ..., "error": null }` on success. |
| `GET /api/stats/pc` | `{ "online": false, "lastSeen": null, "stats": null }` before the first report. When enabled, `stats.zed` contains a workspace, file, `active_seconds`, `last_active_at`, `is_active`, and an optional GitHub `repo` slug. |
| `POST /api/pc/report` | Requires `X-PC-ID`, `X-Timestamp`, and `X-Signature`. Returns 202 after a valid report. The body must not exceed 4096 bytes. The route and handler enforce this limit before deserialization and return 413 for larger reports. The handler verifies the original bytes before Axum decodes the JSON, then checks the report fields. |
| `GET /devjourney?path=...` | Raw GitHub contents JSON for the configured repository. |
| `POST /devjourney/webhook` | Authenticated GitHub push invalidation. Requires `DEVJOURNEY_WEBHOOK_SECRET` and `X-Hub-Signature-256`. Returns 204 after invalidation or a duplicate delivery. |
| `GET /api/github/contributions` | `{ "user": ..., "total": 0, "weeks": [{ "days": [{ "date": ..., "count": 0, "level": 0 }] }], "fetched_at": ... }`. |

Unavailable providers return `null` data with an error. An individual provider route returns 502 for an upstream failure or 503 for missing configuration. The combined route returns 502 when no configured provider succeeds and PC reporting is disabled. A partial result returns 200 with the failed provider in `errors`. Spotify also reports per-endpoint errors within its data when some Spotify requests fail. These errors use fixed messages. They never contain provider response bodies or credentials.

Playback can be absent while rankings and recent tracks remain available. `playback.progress` is the track position when this service read the player, and `playback.fetchedAt` is that moment in Unix milliseconds; clients add the time since `fetchedAt` to show live progress from a cached payload. `playback.timestamp` is Spotify's last state change, not the read time. Time ranges are `short_term` (about four weeks), `medium_term` (about six months), and `long_term` (about one year). The service requests at most ten entries per list. External API access requires outbound HTTPS.

## Website use

The `app/` website reads this API on its server only. Set `API_URL` in the website deployment to this service's base URL. The browser polls the website route `/api/live`, which calls `/api/stats` and returns only display fields. The home page reads `/api/github/contributions` with a 6-hour revalidate. The `/devjourney` pages call `/devjourney?path=...`. Without `API_URL`, those sections show an unavailable state. Never send Spotify credentials or the signing key to the website client.

The Rust proxy owns DevJourney's persistent contents cache. The website fetches these responses with `cache: 'no-store'` and only deduplicates reads within one render. Refreshed proxy data appears on the next page request without another hourly Next.js cache. A configured push webhook invalidates the proxy cache without waiting for its one-hour TTL. Without a successful delivery, normal expiry still applies. Upstream quota exhaustion or a cooldown can delay the next fetch even after invalidation.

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

## Provider access problems

If Spotify token refresh returns HTTP 400, check the client ID, client secret, and refresh token as one credential set. Reauthorize the account with all four scopes after a credential or scope change. A configured token alone does not prove that Spotify will accept it.

If Lanyard returns HTTP 404 for the Discord user ID, check the ID and join the Lanyard server with that account. A bot token does not register a user with Lanyard. This service uses Lanyard for presence. It does not connect a Discord bot to the gateway.

Sources: [Spotify currently playing](https://developer.spotify.com/documentation/web-api/reference/get-the-users-currently-playing-track), [recent tracks](https://developer.spotify.com/documentation/web-api/reference/get-recently-played), [top items](https://developer.spotify.com/documentation/web-api/reference/get-users-top-artists-and-tracks), [Lanyard REST](https://github.com/Phineas/lanyard#api-docs), [GitHub contributions collection](https://docs.github.com/en/graphql/reference/objects#contributionscollection).
