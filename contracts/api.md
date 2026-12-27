# Public API
All routes need `Authorization: Bearer <API_TOKEN>`. Errors: `{"error":{"code":string,"message":string}}` with 400, 401, 404, 409, 422 or 500.

| Route | Body | Success |
|---|---|---|
| `POST /api/runs` (header `Idempotency-Key`) | `repo_url`, `base_branch`, `task`, `setup_command?`, `test_command?`, `max_steps?` (60), `max_tokens?` (500000) | 201 Run (200 if key seen; 409 if same key, different body) |
| `GET /api/runs` | | `Run[]`, newest first, max 50 |
| `GET /api/runs/{id}` | | Run + `pending_approval: Approval or null` |
| `GET /api/runs/{id}/events` | header `Last-Event-ID?` | SSE: `id`=seq, `event`=type, `data`=JSON event |
| `POST /api/runs/{id}/pause`, `/resume`, `/cancel` | | 202 Run; 409 if not allowed in this state |
| `GET /api/runs/{id}/diff` | | `{base_sha, head_sha, patch}` (patch capped at 1 MB, `truncated`) |
| `POST /api/approvals/{id}` | `decision`: approve or reject, `args_hash`, `comment?` | 200 Approval; 409 if already decided or hash differs |

**Run:** `id, repo_url, base_branch, task, status, steps_used, tokens_used, max_steps, max_tokens, pr_url|null, error|null, created_at, updated_at`
**Approval:** `id, run_id, step_no, tool, args, args_hash, status (pending|approved|rejected)`
**Event:** `run_id, seq, type, payload, created_at`

## Event types
| type | payload |
|---|---|
| run.status | `status, reason?` |
| step.planned | `step_no, tool, args, thought` |
| step.started | `step_no, attempt` |
| step.output | `step_no, stream (stdout|stderr), chunk` |
| step.finished | `step_no, ok, summary` |
| approval.requested / approval.decided | `approval_id, step_no` / plus `decision` |
| run.recovered | `epoch, from_step` |
| pr.opened | `url` |

Output chunks are at most 8 KB; 1 MB per step, then truncated.
