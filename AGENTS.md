# Agents

This repository is a local-first GitHub resource indexer (`github-local-indexer`). Run `cargo test` and `cargo clippy -- -D warnings` before opening a pull request.

## Red-team doctrine

Pull-request review follows the red-team doctrine vendored at `third_party/redteam-doctrine/` (source commit `005aa7207445cc98a2c29428a137629681d304b4`, doctrine 0.1.0-draft). The verdict is `pass`, `warn`, or `block`. Every claim must map to evidence: a test name, an artifact field, or a commit SHA. Agents may open pull requests; they never merge. The owner merges. This repository does not run a blocking doctrine workflow.
