# Security
Assume the repo and the model output are hostile (including prompt injection in README files or test output).

## Sandbox container (all required)
- Non-root user; `cap_drop: ALL`; `no-new-privileges`; default seccomp.
- Memory 2 GB, 2 CPUs, pids 256, disk and output limits, command timeout 300 s.
- Network `none` during the agent loop.
- Only mount: the run's workspace. Never the Docker socket, home directory or `.env`.
- Environment built from an empty allowlist.

## Setup command
Runs in a separate container with network, before the loop, with no secrets. It executes untrusted install scripts, so only run repos listed in `ALLOWED_REPOS`.

## Approval required
Push and PR; deleting a tracked file; any command requesting network. Deletes made through `run_command` are not gated; you catch them in the diff before publish. Pattern-matching "dangerous commands" is not a security boundary; the container is.

## Secrets
GitHub token: worker only. LLM key: brain only. Redact both (and token-shaped strings) from events and logs. Brain accepts requests only with `AGENT_SHARED_SECRET` and binds to localhost.

## API
Bearer token on every route, constant-time compare. Validate repo URL as `https://github.com/<allowed owner/repo>` only. Pass arguments to processes as arrays, never through a shell on the host.

## Limit of v1
Docker shares the host kernel. It is not enough for running strangers' code. Do not open this to other users without gVisor or microVMs.
