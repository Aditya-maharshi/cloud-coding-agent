# Durable execution

## Run states
| From | To | When |
|---|---|---|
| queued | running | worker claims |
| running | waiting_approval | next action needs approval |
| waiting_approval | queued | approved or rejected |
| running, queued, waiting_approval | paused | pause requested (applied at a step boundary) |
| paused | queued, or waiting_approval if one is pending | resume |
| running | succeeded | PR opened |
| running | failed | budget exhausted or unrecoverable error |
| any non-terminal | cancelled | cancel |

Terminal: succeeded, failed, cancelled. A crashed run stays `running` with an expired lease and is claimed again.

## Lease and fencing
Claim: select a `queued` run, or a `running` run with `lease_expires_at < now()`, using `SKIP LOCKED`; set owner, `lease_epoch = lease_epoch + 1`, expiry now + 30 s. Heartbeat every 10 s. Every later write is `... WHERE id = $run AND lease_epoch = $epoch` in the same transaction as the event. Zero rows: cancel all tasks, remove own container, exit the run.
All times come from the database clock.

Cancel is issued by the API, not the worker, so it also increments `lease_epoch` in the same transaction. That fences off the running worker, which then cleans up. Pause on a `running` run only sets `pause_requested`. An approval decided while `paused` is stored but the run stays paused.

## Step protocol
1. Ask the brain for a decision (skip if step N already exists).
2. Transaction: insert step `planned` + event `step.planned`.
3. If approval needed: step `awaiting_approval`, create approval, run `waiting_approval`, release lease.
4. Transaction: step `started`, attempts + 1.
5. Execute.
6. For workspace steps: create a checkpoint commit.
7. Transaction: step `succeeded`/`failed`, result, checkpoint sha, events.

A failed command is a normal result the model sees, not a run failure.

## Recovery
On claim: remove containers labelled with this run; materialize a new workspace directory `DATA_DIR/ws/<run>/<epoch>` from the latest checkpoint (else base sha); run setup; then look at the last step.

| Last step status | Replay class | Action |
|---|---|---|
| planned | any | continue from approval check |
| awaiting_approval | any | pending: wait. approved: start it. rejected: mark `rejected` |
| started | pure (list, read, search) | run again |
| started | workspace (write, edit, delete, command) | workspace is already restored, run again |
| started | external (push, PR) | reconcile, then run only if absent |
| succeeded/failed | any | next step |

After 3 attempts of the same step, mark it failed and let the model see the error. After 6, fail the run.

## Checkpoints
`repos/<run>.git` is bare and host-only. Checkpoint = copy the workspace out as a tree into that repo (`git --git-dir=repo --work-tree=ws add -A; write-tree; commit-tree`), keep it under `refs/checkpoints/<step>/<epoch>`. Exclude `.cache/`, `.venv/`, `node_modules/`, `target/` in the repo's `info/exclude`. Excluded files are rebuilt by the setup command; anything else a command installed there is lost on recovery. Say so in the model prompt. Never follow symlinks out of the workspace.

## Exactly-once effects
Real exactly-once is not available. Use deterministic identity plus reconciliation.
- Final commit: author, message and timestamp come from the step row, so a retry produces the same sha.
- Push: branch `agent/<run_id>`. Read the remote sha; equal means done. Never force-push.
- PR: search by head branch; if one exists, record it.
- LLM call: a crash before the decision is stored costs tokens again. Accepted.

## Failpoints
`after_claim`, `after_decide`, `after_step_planned`, `after_step_started`, `after_execute`, `after_checkpoint`, `after_push`, `after_pr_create`, `while_waiting_approval`.
