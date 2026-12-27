# Internal contracts

## Brain: `POST /v1/decide` (header `X-Agent-Secret`)
Request: `{run_id, step_no, task, test_command|null, history: [{step_no, tool, args, ok, output}], budget: {steps_left, tokens_left}}`
Response: `{thought: string (max 500), tool: string, args: object, usage: {input_tokens, output_tokens}}`
Errors: 422 invalid model output (worker retries 3 times), 429 and 503 retry with backoff, 401 fatal.
The brain truncates or summarizes old history to fit the model.

## Tools
| tool | args | class | approval |
|---|---|---|---|
| set_plan | `items: string[]` | pure | no |
| list_files | `path` | pure | no |
| search | `pattern, path?` | pure | no |
| read_file | `path, start_line?, end_line?` | pure | no |
| write_file | `path, content` | workspace | no |
| edit_file | `path, old, new` (old matches exactly once) | workspace | no |
| delete_file | `path` | workspace | if tracked |
| run_command | `command, timeout_s? (max 300), network? (false)` | workspace | if network |
| finish | `commit_message, pr_title, pr_body` | pure | no |
| publish (added by engine, not the model) | `branch, title` | external | yes |

Paths are relative to the workspace; reject absolute paths and `..`.

After `finish`: the engine runs `test_command` as a normal step. If it fails and budget remains, the output goes back to the model. If it passes, the engine adds `publish`. A rejected action is returned to the model with the comment; a rejected `publish` ends the run as `failed` with reason `rejected`.

## Rust traits (define in `domain`, M0)
- `Brain::decide(DecideRequest) -> Result<Decision, BrainError>`
- `Sandbox::prepare(run, epoch, checkpoint?) -> Workspace`; `execute(ws, ToolCall, output_sink) -> ToolResult`; `checkpoint(ws, step_no) -> Sha`; `destroy(run)`
- `GitHost::remote_sha(branch)`, `push(run, sha, branch)`, `find_pr(branch)`, `open_pr(branch, title, body)`
- `Store`: claim, heartbeat, plan_step, start_step, finish_step, set_status, request_approval. All writes take `lease_epoch`.
Use `async-trait` so traits can be used as trait objects.
