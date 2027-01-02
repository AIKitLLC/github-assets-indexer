# github-local-indexer

[![Architecture report: arcade-agent](https://img.shields.io/badge/architecture%20report-arcade--agent-4c6ef5)](https://github.com/tuannx/arcade-agent-action)

> **Onboard via your AI agent:** Feed [`https://github-atlas.com/onboard.md`](https://github-atlas.com/onboard.md) into Claude Code, Codex, Cursor, or ChatGPT — it reads the site and routes you to the right MCP endpoint, repo graph, or comparison.

Local-first GitHub resource indexer — per-repo SQLite + FTS5, optimized for coding agents.

**Repository:** https://github.com/AIKitLLC/github-assets-indexer

## Quick start

```bash
# 1. Install into your git repo (binary + skill + workspace)
cargo install --path .
cd your-git-repo
github-local-indexer install

# 2. Index a GitHub repo
export GITHUB_TOKEN=ghp_...
github-local-indexer repo add owner/name
github-local-indexer sync owner/name --wait

# 3. Search locally
github-local-indexer search "login bug" --json

# 4. Stop tracking a repo (removes it and its indexed data)
github-local-indexer repo remove owner/name
```

Agents read `.github-local-indexer/INDEX.md` first — it reports `last_indexed_at`, `index_age_minutes`, the freshness signal, pending jobs, and the 24-hour async auto-enqueue threshold. A queued job is not a completed refresh.

## Install options

| Method | Command |
|--------|---------|
| Per-repo (default) | `github-local-indexer install` |
| Global binary + skill | `github-local-indexer install --global` |
| Global skill only | `npx skills add tuannx/github-assets-indexer -g -a cursor -y --skill github-local-indexer` |

Per-repo install creates:

```text
.github-local-indexer/   INDEX.md, status.json, index.db
.cursor/bin/           github-local-indexer
.cursor/skills/        github-local-indexer/SKILL.md
.cursor/rules/         github-local-indexer.mdc
```

## Agent workflow

1. Read `.github-local-indexer/INDEX.md` and `status.json`
2. If any registered collection is more than 24 hours old, run `github-local-indexer sync owner/repo` without `--wait` when no source job is pending/running; report the stale collections and job ID. This queues work but does not itself run a worker.
3. `github-local-indexer search "<query>" --json` (local only; mention stale collection ages)
4. Only add/initialize an unindexed repo after the user requests or confirms it
5. Remote GitHub only when user explicitly asks

## Development

**Requires Rust 1.88 or newer for development.** The locked `wiremock` test dependency uses let chains, stabilized in Rust 1.88.

```bash
cargo test
cargo clippy -- -D warnings
cargo run -- doctor
```

CI runs these checks automatically for pull requests from forks, or manually from the Actions tab (`.github/workflows/ci.yml`): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.

## Docs

- [GitHub Local Indexer — Minimum Features Implementation Guide](./doc/IMPLEMENTATION-MINIMUM.md) — slices S0–S9 done, S10 planned
- [Requirements](./doc/design/github-local-indexer-solution-requirements.md)

## Status (v0.1)

| Feature | Status |
|---------|--------|
| Issues, comments, PRs, reviews, inline comments | Done |
| FTS5 local search | Done |
| Incremental sync + checkpoint overlap | Done |
| Per-repo workspace + INDEX.md for agents | Done |
| Job queue (`sync` / `jobs run`) | Done |
| Agent auto-enqueue after a collection is stale for 24 hours | Done (job worker still required) |
| Daemon / auto-poll | Planned (S10) |
| Projects v2, Wiki | Planned (S10) |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, architecture, testing rules (no real GitHub API in tests), and PR conventions.

## License

[MIT](./LICENSE) © 2026 AI Kit LLC

## More from AI Kit

- [Game & Product Design Skills](https://aikitllc.github.io/game-product-design-skills/) — searchable game design, economy, UX and polish catalogs your AI coding agent can query before it builds. Install: `npx skills add AIKitLLC/game-product-design-skills`.
