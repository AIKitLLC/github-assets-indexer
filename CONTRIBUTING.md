# Contributing

Thanks for helping build github-assets-indexer. This guide covers setup, the layout, and what a pull request needs.

## Setup

Requires a current stable Rust toolchain (`rustup update stable`). Note: `Cargo.lock` currently pulls crates that require Rust 1.86+, so an older toolchain (e.g. 1.85) will fail to build.

```bash
git clone https://github.com/AIKitLLC/github-assets-indexer.git
cd github-assets-indexer
cargo test                     # unit tests in src/ and integration tests in tests/
cargo clippy -- -D warnings    # lint, as in CI
cargo run -- doctor            # environment sanity check
```

## Architecture

```text
src/domain       types, freshness, sync cursor (pure domain logic)
src/application  ports, services, install/artifacts
src/adapters     adapters: github, sqlite, fake
src/cli          command-line interface
```

The domain is dependency-free; adapters implement the ports defined in `application`. Tests exercise the domain and services through the fake adapter.

## Testing

**Tests must not call the real GitHub API.** Integration tests use wiremock (`tests/github_provider.rs`) and the fake adapter. Never put a real `GITHUB_TOKEN` in tests, logs or fixtures — use fixture files under `fixtures/` instead.

## Status (v0.1)

See the `Status (v0.1)` table in the README. S10 work (daemon/auto-poll, Projects v2, Wiki) is planned and described in `doc/IMPLEMENTATION-MINIMUM.md`.

## Branches and pull requests

- Keep changes focused; small PRs merge faster.
- Describe what changed and why, and link the issue (`Closes #N`).
- CI runs `cargo test` and `cargo clippy -- -D warnings`.
- Looking for something to work on? Filter issues by the `good first issue` or `help wanted` labels.
