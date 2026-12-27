# Prompts
Use a fresh conversation per milestone. Run `/swarm` on Pro in the Antigravity app or CLI. Swarms drain quota much faster than one agent, so keep them small.
Suggested models: strongest available for coordinator and verifier, a lighter one for workers.

## M0 (no swarm)
```
Read AGENTS.md, all of docs/ and contracts/, and migrations/. Do milestone M0 only.
Create the Cargo workspace, agent/ and web/ skeletons, docker-compose.yml (Postgres 17, Redis),
Makefile, sandbox/Dockerfile (non-root, python, git), CI, and tests/fixtures/buggy-calc.
Define domain types and the Brain, Sandbox, GitHost and Store traits from contracts/internal.md.
Show me your plan and wait before writing code.
```

## Standard header (paste at the top of M1 to M6)
```
/swarm Do milestone <ID> from docs/06-milestones.md. Read AGENTS.md first.
At most 3 workers and 1 verifier. Give each editing worker its own git worktree.
Each worker brief must state: files it owns, files it must not touch, docs to read, done criteria.
Coordinator alone edits domain, contracts, migrations and root files, and merges.
Verifier runs make check and make crash, uses the durability-review skill, and pastes real output.
No test may be skipped or weakened. Ask me before changing any contract.
Post the work split on the board, then wait for my OK.
```

## Worker splits (append to the header)
**M1:** @store: `crates/store` (claim, heartbeat, fenced writes, events). @engine: `crates/engine` (state machine, step protocol, recovery). @crash-tests: `core/tests` (fakes, failpoint harness), written from docs/03 and docs/05, not from the engine code.

**M2:** @sandbox: container lifecycle and limits. @tools: tool execution and output truncation. @checkpoint: bare repo, snapshot, restore. All inside `crates/sandbox`, separate modules; @sandbox owns `lib.rs`.

**M3:** @brain: `agent/`. @client: HTTP `Brain` implementation in `crates/server`. @e2e: end-to-end tests.

**M4:** @api: routes, auth, SSE. @control: pause, resume, cancel, approvals in engine and store. @web: `web/`.

**M5:** @githost: `crates/githost`. @wiring: finalize flow in engine. @tests: fake GitHost and crash cases.

**M6:** @security: redaction and sandbox cases. @ops: deploy files. @docs: README and demo script.

## When something breaks
```
Do not patch yet. Reproduce <failure> with a failing test, state the root cause and which
invariant in AGENTS.md it violates, then propose the smallest fix.
```

## Gate check (new single-agent conversation)
```
Audit milestone <ID> against its gate and docs/03. You did not write this code.
List what is missing, stubbed, hardcoded, or only tested with mocks. Change nothing.
```
