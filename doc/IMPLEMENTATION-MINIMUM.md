# GitHub Local Indexer — Minimum Features Implementation Guide

> Version: 0.2
> Reference: [github-local-indexer-solution-requirements.md](./design/github-local-indexer-solution-requirements.md)
> Principle: **each slice must compile, pass its tests, and run independently** before work moves to the next slice.

## Purpose of this guide

The full requirements document (~1,300 lines) describes a complete MVP. This guide reduces it to **the shortest path** to a working Rust binary that can store sources, index issues and pull requests, search locally, and then grow incrementally.

**Completed (S0–S9 + agent workspace):**

- Issues, comments, PRs, PR comments, reviews, inline review comments
- Per-repo workspace `.github-local-indexer/` + agent skill/rule
- Incremental checkpointing with an overlap window
- Child sync only for parents returned in the incremental batch

**Not implemented (S10+):**

- GitHub Projects v2 (GraphQL), Wiki git adapter
- Daemon `run`, lease recovery, and complete retry/backoff
- Complete freshness/sync_health model (failure, confirmed_stale)
- Remote fallback search

---

## Decision gates (finalized)

| Gate | Decision |
|------|-----------|
| Runtime | Rust stable, `tokio` multi-thread |
| Storage | **Per-repo** SQLite at `.github-local-indexer/index.db`; global `~/.local/share/...` only when `GITHUB_LOCAL_INDEXER_GLOBAL=1` |
| Agent integration | `INDEX.md` + `status.json` + Cursor skill/rule; refresh after every mutation |
| Execution | `sync --wait` in the foreground; job queue + `jobs run`; daemon in S10 |
| Credential | `GITHUB_TOKEN` environment variable only (keychain later) |
| Provider | Fake provider in tests; GitHub REST starting in S4 |
| Architecture | `domain` → `application` (ports) → `adapters` → `cli` |
| Incremental | Issues: `since` param; PRs: `sort=updated&direction=desc` + page cutoff (no `since` on `/pulls`) |

---

## Crate structure

```text
src/
  main.rs
  lib.rs
  cli/
  domain/                 # + project.rs, sync_cursor.rs
  application/            # + artifacts.rs, install.rs, bootstrap.rs
  adapters/
    sqlite/
    github/
    fake/
```

**Dependency rule:** `cli → application → domain`; `adapters` implement the ports from `application`.

**Per-repo workspace (after `install`):**

```text
.github-local-indexer/
  INDEX.md          ← agent đọc TRƯỚC
  status.json
  manifest.json
  config.json
  index.db          ← gitignored
.cursor/
  bin/github-local-indexer
  skills/github-local-indexer/
  rules/github-local-indexer.mdc
```

---

## Slice roadmap

| Slice | Status | Contents |
|-------|-----------|----------|
| S0 | ✅ | CLI skeleton + `doctor` |
| S1 | ✅ | SQLite bootstrap + migration |
| S2 | ✅ | `repo add` / `repo list` |
| S3 | ✅ | Resources + FTS5 + fake ingest |
| S4 | ✅ | GitHub REST initial sync issues |
| S5 | ✅ | Issue comments + parent context |
| S6 | ✅ | Durable job queue (minimal) |
| S7 | ✅ | Checkpoint incremental + overlap |
| S8 | ✅ | `status` + freshness TTL 15 minutes |
| S9 | ✅ | PRs + all PR contribution types |
| S9b | ✅ | `install`, agent skill, INDEX.md artifacts |
| S10 | 🔲 | Projects, Wiki, daemon, full freshness |

---

## Agent workflow (default after install)

1. Read `.github-local-indexer/INDEX.md` and `status.json`
2. Read the age of each collection because the source-level age is its latest local write and can hide older collections.
3. If any collection exceeds `auto_sync_after_minutes` (default 1440) and its source has no pending or running job, run `sync owner/repo` without `--wait`; report the stale collection and job ID.
4. Run `search "<query>" --json` (local only), even if a refresh was just enqueued.
5. If a collection is only stale under a shorter TTL or already has a job, report its age and status without enqueuing a duplicate.
6. Add and initially sync an unregistered repository only when the user requests or confirms it.
7. An enqueued job does not mean the cache has been refreshed; report completion only after the worker succeeds.
8. Access remote GitHub only when the user asks.

The CLI **requires a workspace** (`config.json` somewhere in the current directory tree). If it is not installed yet:

```text
no project workspace found — run `github-local-indexer install` inside a git repo
```

Global DB fallback: `export GITHUB_LOCAL_INDEXER_GLOBAL=1`

---

## Coding rules for each slice

1. **One PR per slice** — do not skip ahead to another slice.
2. **Test before adding a dependency** — domain unit tests plus SQLite integration tests.
3. **Do not leak DTOs** — GitHub structs belong only in `adapters/github`.
4. **Keep transactions short** — upsert the resource and FTS row in the same transaction.
5. **Do not use `unwrap()` in production paths** — use `Result` and `thiserror`.
6. **The CLI must not call SQLite directly** — always go through an application service.

---

## Standard development commands

```bash
cargo test
cargo fmt
cargo clippy -- -D warnings
cargo run -- doctor

# Cài vào repo hiện tại
cargo run -- install

# Trong consumer repo
.cursor/bin/github-local-indexer search "keyword" --json
```

---

## Mapping slice → requirements

| Slice | Requirements coverage |
|-------|----------------------|
| S0 | CLI skeleton, NFR-005 |
| S1 | §8 schema, migration |
| S2 | FR-001, FR-002, UC-001 (partial) |
| S3 | FR-017, FR-018, FR-020 (local search) |
| S4 | FR-005, G-001 (issues only) |
| S5 | §5.2 Issues comments |
| S6 | FR-012 (minimal queue) |
| S7 | FR-006, G-003 |
| S8 | G-004 (simplified) |
| S9 | §5.2 Pull requests + reviews |
| S9b | Skill interface P0, local-first agent |

---

## Next steps

**Slice S10**, in this order:

1. `daemon run` + lease recovery
2. Projects v2 (GraphQL)
3. Wiki git adapter
4. Full freshness/sync_health model
5. Remote fallback (explicit opt-in)
