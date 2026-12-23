# DevJourney proxy
[Docs](../README.md) / [Stats API](../stats-api.md) / DevJourney proxy

`GET /devjourney` and `GET /devjourney?path=folder%2Ffile.md` preserve the previous website's response shape. The API returns the GitHub contents object or directory array without an envelope. Set `DEVJOURNEY_REPO_OWNER` and `DEVJOURNEY_REPO_NAME` only if the defaults differ. A dedicated `DEVJOURNEY_GITHUB_TOKEN` can increase the rate limit. Do not configure a token that can read private repository content. The public proxy makes every allowed file in that repository accessible to visitors. The proxy rejects traversal and returns fixed error text without upstream response bodies.

The Rust proxy enforces its own upstream quota controls; the website's cache is not a security boundary:

- Successful contents reads are cached for 1 hour. Failures, including missing paths, are cached for 30 seconds. The cache holds at most 64 paths and 16 MiB of response bodies; each upstream response is still limited to 4 MiB.
- Cache misses are serialized, and concurrent reads of the same path reuse the first result. At most 16 requests per API replica can be fetching or waiting for a fetch; excess misses return 503 with `Retry-After: 1`. Shared-mode waiters also have a bounded deadline. Fresh cached contents do not wait for this queue.
- All paths share a rolling 1-hour upstream budget: 30 calls without `DEVJOURNEY_GITHUB_TOKEN`, or 300 with it. Rejected paths and cache hits spend no quota. Every attempted upstream call counts, including errors and requests whose caller disconnects. Exhausting the budget returns 429 with `Retry-After`; cached contents remain available.
- GitHub 403/429 responses pause all further cache misses for at least 60 seconds. A longer `Retry-After` or an exhausted `X-RateLimit-Reset` extends the pause. An otherwise successful response that exhausts GitHub quota also starts that pause. Other upstream failures except 404 pause misses for 30 seconds. During a pause, uncached reads return 503 with the remaining `Retry-After`, without calling GitHub.

With `REDIS_URL`, these budgets, cache entries, and cooldowns are cluster-wide and survive API restarts. Without it they are per process and reset on restart. Sharing a GitHub token or egress IP with other services still requires accounting for those consumers separately. Ingress admission bounds traffic before it reaches upstream providers; it is separate from the much smaller upstream cache-miss budget. A visitor can exhaust this route's deliberately small miss budget, but cannot multiply it by selecting different API replicas.

## Push-driven invalidation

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
