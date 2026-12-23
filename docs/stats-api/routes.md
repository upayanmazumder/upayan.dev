# Routes
[Docs](../README.md) / [Stats API](../stats-api.md) / Routes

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
