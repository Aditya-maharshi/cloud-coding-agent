# Product

## User and outcome
One developer (you) submits a task against a GitHub repo and gets back a reviewable pull request, watching progress live.

## Flow
1. Submit repo, base branch, task, optional setup and test commands.
2. System clones, creates an isolated workspace, runs setup.
3. Agent loop: decide, execute, record, checkpoint.
4. User watches events; can pause, resume, cancel.
5. Risky actions wait for approval.
6. Agent calls `finish`; system runs the test command; user reviews the diff.
7. On approval: commit, push branch, open PR.

## v1 features
- Repo ingestion: file tree, search, read. No vector database.
- Plan: the model writes a short plan as its first step and can revise it.
- Create, edit, delete files. Run commands. Read failures and retry.
- One branch and one final commit per run; internal checkpoints per step.
- Persistent sessions, approvals, live logs.
- Step and token budgets per run.

## Non-goals for v1
Multiple users, billing, GitHub App, GitLab, Kubernetes, microVMs, multi-agent orchestration inside the product, vector search, IDE extension, browser automation, following up on PR review comments.

## Success
- Fixes the failing test in `tests/fixtures/buggy-calc` and opens a PR.
- Still does so when the worker is killed at any failpoint.
- No duplicate branch, commit or PR after recovery.
- No secret appears in the sandbox, logs or events.

## Cut order if stuck
1. Web polish 2. Pause button (keep cancel) 3. PR creation (keep branch push) 4. Real-LLM quality tuning.
Never cut: crash recovery, sandbox limits, approvals.
