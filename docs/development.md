# Development
[Docs](README.md) / Development

## Requirements

- Rust 1.97 or later
- Node 22
- pnpm 11.28.5

## API checks

Run these commands from the repository root:

```sh
cargo run --manifest-path api/Cargo.toml
cargo test --manifest-path api/Cargo.toml --locked
TEST_REDIS_URL=redis://127.0.0.1:6379/0 cargo test --manifest-path api/Cargo.toml --locked -- --include-ignored
cargo fmt --manifest-path api/Cargo.toml --check
cargo clippy --manifest-path api/Cargo.toml --locked --all-targets -- -D warnings
cargo fmt --manifest-path api/client/Cargo.toml --check
cargo clippy --manifest-path api/client/Cargo.toml --locked --all-targets -- -D warnings
```

The distributed tests need an isolated Valkey or Redis server in `TEST_REDIS_URL`. Never use the production server.

## Website checks

Run these commands from `app/`:

```sh
pnpm lint
pnpm format:check
pnpm type-check
pnpm test
pnpm build
```

## Dependency checks

Frontend CI runs `pnpm audit --audit-level high` before lint, type, test, and build checks.
Run this command from `app/`. Keep the security overrides in `app/pnpm-workspace.yaml` and regenerate `app/pnpm-lock.yaml` after an override change.
The current overrides require `cross-spawn` 7.1.1 or later in the 7.x series and `minimatch` 11.0.7 or later in the 11.x series.

## CI

Every pull request runs the website checks and the API checks. Only validated `main` API changes publish a container. Vercel builds the website.
