# Milestones
Do them in order. Do not start the next until you pass the gate and commit.

| ID | Delivers | Mode | Gate (you verify) |
|---|---|---|---|
| M0 | Scaffold, Compose, Makefile, `domain` traits and types, migration applied, fixture, CI | single agent | `make up && make check` passes; you read the traits |
| M1 | Durable engine + store with fakes, failpoints | swarm | `make crash` passes for engine failpoints; stale-worker test passes |
| M2 | Docker sandbox, tools, checkpoints, restore | swarm | sandbox security cases pass; kill during a command, files restore |
| M3 | Python brain, HTTP client, real loop on fixture | swarm | fake end to end passes; one real-model run fixes the fixture |
| M4 | API, SSE, approvals, pause/resume/cancel, web | swarm | you drive a run from the browser and restart the api mid-run |
| M5 | GitHost: commit, push, PR, reconciliation | swarm | real PR on the test repo; kill at `after_push` and `after_pr_create`, still one PR |
| M6 | Hardening, budgets, redaction, VM deploy, README demo | swarm | every check in `05-testing.md` passes |

M1 is first on purpose: it is the riskiest part and needs neither Docker nor a model.

## Demo to record
Start a run, `kill -9` the worker while tests execute, restart it, show it finish and open one PR.
