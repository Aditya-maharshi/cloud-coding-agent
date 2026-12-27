# Testing

## Layers
- Engine: real Postgres, fake brain, fake sandbox. Deterministic.
- Sandbox: real Docker.
- Brain: `FakeProvider`, schema and malformed-output tests.
- End to end: fake brain first, real model last.

## Crash matrix (`make crash`)
For each failpoint in `03-durable-execution.md`: start a scripted run, let the worker abort, start a new worker without the failpoint, then assert:
- run reaches `succeeded`
- event `seq` has no gaps or duplicates
- final file tree equals the no-crash run
- exactly one remote branch commit and one PR (use a fake GitHost with call counts)
- no container left behind

## Other required cases
- Stale worker: freeze worker A past lease expiry, let B claim, unfreeze A; all A's writes are rejected.
- Redis stopped for a whole run: still succeeds.
- Approval for action X cannot approve action Y.
- Two approval clicks: one effect.
- Sandbox: no network, cannot read host paths, fork bomb and huge output are contained, symlink to `/etc` does not leak.
- Secret canary: put a fake token in env; grep events, logs, prompts and the sandbox for it.
- SSE reconnect from `Last-Event-ID` shows no loss or duplicate.

## Fixture
`tests/fixtures/buggy-calc`: small Python project, stdlib `unittest`, one failing test, no dependencies.
