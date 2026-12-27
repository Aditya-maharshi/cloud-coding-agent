# Project rules

## What this is
A durable cloud coding agent. Rust owns state and execution. Python only decides the next action. React only displays and approves.

## Read before coding
`docs/01-product.md`, `docs/02-architecture.md`, your milestone in `docs/06-milestones.md`, and the contracts you touch. Touching the engine or sandbox: also `docs/03-durable-execution.md` and `docs/04-security.md`.

## Layout
- `core/` Cargo workspace: `crates/{domain,store,engine,sandbox,githost,server}`
- `agent/` Python FastAPI "brain"
- `web/` React + TypeScript + Vite
- `migrations/` SQLx migrations. Append only
- `contracts/` Interfaces. Frozen unless the human approves a change

## Invariants (breaking one is a failed task)
1. PostgreSQL is the only source of truth. Losing Redis or a worker process loses no state.
2. Record intent before a side effect, and the result after it.
3. Every write by a worker checks `lease_epoch`. Zero rows updated means stop work immediately.
4. A recorded model decision is never requested again.
5. External effects (push, pull request) are reconciled against GitHub before retrying.
6. Approval is bound to the hash of the exact action.
7. Nothing from the repo or the model executes outside the sandbox.
8. No secret enters the sandbox, a log, an event, or a model prompt.

## Code standards
- Rust: no `unwrap`/`expect` outside tests and startup; `thiserror` in libraries, `anyhow` in binaries; `tracing` for logs; SQLx with bound parameters only; timeouts on every network and process call; no blocking calls in async code.
- Python: type hints everywhere, Pydantic models at every boundary, `ruff` and `mypy` clean.
- TypeScript: `strict`, no `any`.
- Tests ship in the same change as the code. Do not delete, skip or weaken a test to make it pass.

## Commands (created in M0, keep them working)
- `make up` start Postgres and Redis
- `make check` format, lint, type-check, unit and integration tests
- `make crash` crash-recovery suite
- `make dev` run api, worker, agent, web

## Working rules
- Edit only the paths your brief gives you. Need another path? Ask the coordinator.
- Only the coordinator edits `core/Cargo.toml`, `core/crates/domain`, `migrations/`, `contracts/`, root files.
- Do not add a dependency, service or framework not in `docs/02-architecture.md` without asking.
- If a contract is ambiguous or wrong, stop and ask. Do not guess.
- Done means: `make check` passes, you paste the output, and `docs/STATUS.md` is updated.
- Never run `git push`, `git reset --hard`, or delete files outside your brief.
