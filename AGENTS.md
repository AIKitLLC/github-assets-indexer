# Agents

This repository is a local-first GitHub resource indexer (`github-local-indexer`). Run `cargo test` and `cargo clippy -- -D warnings` before opening a pull request.

## Review doctrine

Pull-request review follows the public ArcadeAttest review loop (https://github.com/arcade-red-team/arcade-attest, MIT License, Copyright (c) 2026 Tony Nguyen), pinned at commit `1ee3049faa6b3b6dfc5f5cf1cab5ad0d32006964`. The analyzer is arcade-agent (https://github.com/arcade-agent/arcade-agent, MIT License, Copyright (c) 2026 Duc Le), run as the Action pinned at release v0.4.1 (`2fde72bcf6cd1f861b8f25b09c0a1d7bc83b820d`) in `.github/workflows/architecture.yml`.

The verdict is `pass`, `warn`, or `block`. Every claim must map to evidence: a test name, an artifact field, or a commit SHA. No LLM judge. Agents may open pull requests; they never merge. The owner merges. This repository does not run a blocking doctrine workflow and does not use ArcadeAttest's on-chain or EAS features.
