# Repository Guidelines

## Project Overview

This repository contains a Rust stats API and the Next.js portfolio website. The API serves Spotify, Discord presence, signed Linux PC health reports, GitHub contributions, and a DevJourney GitHub contents proxy. The website reads the API on its server through `API_URL`.

## Architecture & Data Flow

- `api/src/main.rs` validates environment settings, creates one shared `reqwest::Client`, constructs providers, and registers Axum routes.
- `GET /api/stats` fetches Spotify and Discord concurrently. Separate 10-second and 15-second caches store both successes and failures. With `REDIS_URL`, provider caches and refresh leases are shared across replicas. The response keeps partial data and reports provider errors.
- `api/src/spotify.rs` refreshes an OAuth token and fetches playback, recent tracks, and top items. `api/src/discord.rs` reads Lanyard presence, not a Discord bot gateway.
- `api/client/src/main.rs` reads Linux CPU, memory, root disk, and uptime data. It signs one report and exits. `api/src/pc.rs` verifies HMAC-SHA256 and atomically stores the latest report and replay watermark in the shared coordinator when configured; standalone mode uses process memory.
- `api/src/devjourney.rs` proxies a configured GitHub repository's contents. It returns the raw GitHub JSON shape used by the previous website.
- `api/src/store.rs` connects to the private Valkey/Redis coordinator for shared provider caches, leases, and global ingress admission. Multi-replica deployments require `REDIS_URL`; coordinator errors fail closed. `/ready` checks it, while `/health` checks only the process.
- `app/src/app/` holds the home page, `/projects/[slug]`, `/certificates`, `/devjourney/[[...path]]`, metadata routes, and `/api/live`. Server components fetch `API_URL` directly. The browser polls only same-origin `/api/live`.
- `app/src/data/*.ts` holds all site copy and content. `app/src/components/shell/section.tsx` holds the ruled `Section` every home section uses. The sticky header has only the name and a Resume link; there is no search, animation, smooth-scroll, or page-transition library.

## Key Directories

- `docs/`: Human documentation. Start at `docs/README.md`. Each page links one level deeper.
- `api/src/`: HTTP routes, provider clients, and PC report validation.
- `api/client/`: Separate Linux reporter crate with its own `Cargo.lock`. It is not part of the API image or a Cargo workspace.
- `app/src/app/`: App Router pages and root layout.
- `app/src/api/`, `app/src/components/`, `app/src/lib/`: Frontend HTTP, UI, and shared utilities.
- `.github/workflows/`: Every PR runs frontend, API, and deployment checks. Only validated `main` API changes publish a container. Vercel builds the website. `.husky/` holds hooks for staged `app/` changes.
- `k8s/apps/upayan-api/`: Production backend manifests and SOPS-encrypted Secrets. ArgoCD reads this repository. Image Updater commits digest pins here as `noodle-cluster`. Keep cluster registration in `upayanmazumder/cluster`.

## Development Commands

Run Rust commands from the repository root, or enter the relevant crate directory.

```sh
cargo run --manifest-path api/Cargo.toml
cargo test --manifest-path api/Cargo.toml --locked
TEST_REDIS_URL=redis://127.0.0.1:6379/0 cargo test --manifest-path api/Cargo.toml --locked -- --include-ignored
cargo fmt --manifest-path api/Cargo.toml --check
cargo clippy --manifest-path api/Cargo.toml --locked --all-targets -- -D warnings
cargo fmt --manifest-path api/client/Cargo.toml --check
cargo clippy --manifest-path api/client/Cargo.toml --locked --all-targets -- -D warnings
```

`docs/development.md` holds the same commands with the dependency audit and CI notes.

`GET http://127.0.0.1:8080/health` checks the process. `GET /api/stats` returns the combined stats. Run the Linux client from `api/client/` with `cargo build --release` and `./target/release/pc-report-client`.

Run frontend commands from `app/`:

```sh
pnpm install --frozen-lockfile
API_URL=http://127.0.0.1:8080 pnpm dev
pnpm lint
pnpm format:check
pnpm type-check
pnpm test
pnpm build
```

## Code Conventions & Common Patterns

- Keep provider construction and shared state in `api/src/main.rs`. Inject HTTP clients and base URLs through constructors for local upstream tests.
- Use typed `serde` output fields to limit public data. Return fixed upstream error text instead of response bodies or credentials. Preserve the combined route's partial-result behavior.
- Keep the PC signing input byte-exact: `timestamp\nPC_ID\nJSON body`. Match the client and server when changing the report format.
- Follow `app/AGENTS.md` for detailed frontend rules. Use one concern per file, named component exports, colocated hooks and types, and `@/*` imports for `app/src/*`.
- Import validated frontend environment values from `@/env`. Use `src/api/` for HTTP requests and `src/lib/query.ts` for shared query settings. Keep client components limited to interactive UI.
- Let Prettier sort frontend imports and Tailwind classes. The root Husky hooks format staged `app/` files and check Conventional Commit messages for app changes.
- When a change alters routes, settings, setup steps, or commands, update the matching page in `docs/` in the same change.
- Keep Kubernetes Secrets SOPS-encrypted. Use the existing `.sops.yaml` recipients and KSOPS generator. Validate deployment changes with `python3 scripts/check-deployment.py /tmp/upayan-api.yaml` and `kubeconform -strict -summary -ignore-missing-schemas /tmp/upayan-api.yaml`.
- API image publication excludes changes confined to `k8s/` to prevent an image digest feedback loop. Preserve this filter.

## Important Files

- `api/src/main.rs`: service entry point, route contract, configuration, caches, and HTTP tests.
- `api/src/pc.rs` and `api/client/src/main.rs`: signed report contract and Linux metric collection.
- `api/src/devjourney.rs`: path validation and GitHub proxy contract.
- `api/.env.example` and `docs/stats-api.md`: server settings and setup. Route shapes are in `docs/stats-api/routes.md`, provider setup in `docs/stats-api/providers.md`, and PC timer setup in `docs/pc-reporter.md`.
- `app/src/env.ts`, `app/src/api/client.ts`, `app/src/app/layout.tsx`: frontend environment, HTTP client, and provider composition.
- `app/AGENTS.md`: detailed frontend conventions. The website deploys to Vercel (project `upayan-dev`, root directory `app`).

## Runtime/Tooling Preferences

- Use Rust 1.97 or later for both edition-2024 crates. Keep both Cargo lockfiles current. CI uses `cargo fmt`, tests, and Clippy with warnings denied.
- Use Node 22 and pnpm 11.28.5 for `app/`. There is no root `package.json`. Check `app/package.json` for the current Next.js version.
- `API_URL` (server only) is optional. `NEXT_PUBLIC_SITE_URL` defaults to `https://upayan.dev`. `SKIP_ENV_VALIDATION=true` is reserved for checks.
- The React Compiler is on. Motion is interaction feedback (hover/focus colour, disclosure, lightbox enter) plus the scroll-linked footer wordmark; respect `prefers-reduced-motion`.
- Keep `api/.env`, Spotify credentials, `SIGNING_KEY`, and GitHub tokens out of commits and browser bundles. Use `api/.env.example` for key names. Set `CORS_ORIGIN` only for direct browser requests.
- Read `app/node_modules/next/dist/docs/` before changing Next.js behavior, as required by `app/AGENTS.md`.

## Testing & QA

- API tests use local Axum upstreams and real HTTP calls for partial failures, filtering, signatures, replay rejection, and proxy paths. Distributed tests in the PC, store, and DevJourney modules require an isolated `TEST_REDIS_URL` and `--include-ignored`; CI runs them against a pinned Valkey service.
- Frontend tests use Vitest, jsdom, and Testing Library. Place tests beside source in `__tests__/`. Import Vitest helpers explicitly and assert user-visible behavior.
- `app/src/test/setup.ts` installs jest-dom matchers and cleanup. Use `SKIP_ENV_VALIDATION=true` when tests import `@/env` without a URL.
- No coverage threshold or end-to-end suite is configured. The PC client has no automated tests. Smoke changed routes and the actual one-shot client when behavior changes.
