# Status
Current milestone: M0 (complete — awaiting human gate review & commit)

| Milestone | State | Evidence | Open issues |
|---|---|---|---|
| M0 | Done (local checks passed) | Rust (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` 10 passed, `engine --features failpoints` 1 passed); Python (`ruff`, `mypy`, `pytest` 7 passed); Web (`tsc --noEmit`, `vite build`); Fixture (`buggy-calc` 5 ok / 1 expected FAIL) | `docker` and `make` not installed locally; run `make up && make check` on a host with Docker/Make to verify live Postgres 17 migration and sandbox image build |

## Decisions made during build
- 2026-12-27: Extracted `cloud-agent-build-pack.zip` and initialized local git repo (`ffd17b0`) before scaffolding M0.
- 2026-12-27: Added `migrate` subcommand to `core/crates/server` using `sqlx::migrate!("../../../migrations")` so `make up` and CI apply `migrations/0001_init.sql` without needing `sqlx-cli`.

