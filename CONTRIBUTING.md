# Contributing

Thanks for helping build github-assets-indexer. This guide covers setup, the layout, and what a pull request needs.

## Setup

Requires a current stable Rust toolchain (`rustup update stable`). Note: `Cargo.lock` currently pulls crates that require Rust 1.86+, so an older toolchain (e.g. 1.85) will fail to build.

```bash
git clone https://github.com/AIKitLLC/github-assets-indexer.git
cd github-assets-indexer
cargo test                     # unit tests in src/ and integration tests in tests/
cargo clippy -- -D warnings    # lint; treat warnings as errors
GITHUB_LOCAL_INDEXER_GLOBAL=1 cargo run -- doctor  # environment sanity check
```

The global flag lets the check run on a fresh clone without an installed project workspace. It uses the local user data directory.

## Architecture

```text
src/domain       types, freshness, sync cursor (pure domain logic)
src/application  ports, services, install/artifacts
src/adapters     adapters: github, sqlite, fake
src/cli          command-line interface
```

The domain contains business logic and local workspace configuration. It does not depend on the application, adapter, or CLI layers. Adapters implement the ports defined in `application`. Tests exercise the domain and services through the fake adapter.

## Testing

**Tests must not call the real GitHub API.** Integration tests use wiremock (`tests/github_provider.rs`) and the fake adapter. Never put a real `GITHUB_TOKEN` in tests, logs or fixtures — use fixture files under `fixtures/` instead.

## Status (v0.1)

See the `Status (v0.1)` table in the README. S10 work (daemon/auto-poll, Projects v2, Wiki) is planned and described in `doc/IMPLEMENTATION-MINIMUM.md`.

## Branches and pull requests

- Keep changes focused; small PRs merge faster.
- Describe what changed and why, and link the issue (`Closes #N`).
- Run `cargo test` and `cargo clippy -- -D warnings` locally before opening a PR. The Architecture workflow reports architecture changes only.
- Looking for something to work on? Filter issues by the `good first issue` or `help wanted` labels.
