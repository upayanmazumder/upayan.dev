# Stats API
[Docs](README.md) / Stats API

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

Install Rust 1.97 or later. Copy `.env.example` to `.env` inside `api/`. Configure Spotify, Discord, GitHub contributions, or [PC reporting](pc-reporter.md). Start the service from `api/`:

```sh
cargo run
```

Check `http://127.0.0.1:8080/health` and `http://127.0.0.1:8080/api/stats`. Keep `.env` private. Bind to loopback by default. Use a TLS reverse proxy for public access. Set `BIND_HOST=0.0.0.0` only when the deployment needs it. Set `CORS_ORIGIN` to the exact website origin for direct browser requests. Server-side website requests do not need CORS.

## Website use

The `app/` website reads this API on its server only. Set `API_URL` in the website deployment to this service's base URL. The browser polls the website route `/api/live`, which calls `/api/stats` and returns only display fields. The home page reads `/api/github/contributions` with a 6-hour revalidate. The `/devjourney` pages call `/devjourney?path=...`. Without `API_URL`, those sections show an unavailable state. Never send Spotify credentials or the signing key to the website client.

The Rust proxy owns DevJourney's persistent contents cache. The website fetches these responses with `cache: 'no-store'` and only deduplicates reads within one render. Refreshed proxy data appears on the next page request without another hourly Next.js cache. A configured push webhook invalidates the proxy cache without waiting for its one-hour TTL. Without a successful delivery, normal expiry still applies. Upstream quota exhaustion or a cooldown can delay the next fetch even after invalidation.

## More detail

- [Routes](stats-api/routes.md): every endpoint and its response.
- [Providers](stats-api/providers.md): Spotify, Discord, and GitHub setup and fixes.
- [DevJourney proxy](stats-api/devjourney.md): the GitHub contents proxy, limits, and the push webhook.
- [Multiple replicas](stats-api/scaling.md): shared Valkey state for more than one API process.
- [Deploy and run](stats-api/deployment.md): local checks, the container, and production.
- [PC health reporter](pc-reporter.md): the Linux client that sends PC status.
