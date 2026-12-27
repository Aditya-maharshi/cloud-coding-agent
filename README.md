# Cloud Coding Agent: build pack for Antigravity /swarm

Give a task and a repository. The system works in an isolated container, edits code, runs tests, asks for approval, and opens a pull request. It survives being killed at any point.

## Read order
| File | What it decides |
|---|---|
| `AGENTS.md` | Rules every agent follows |
| `docs/01-product.md` | Scope, user flow, non-goals |
| `docs/02-architecture.md` | Components, stack, decisions |
| `docs/03-durable-execution.md` | The core. Read this one yourself, fully |
| `contracts/api.md`, `contracts/internal.md` | Interfaces workers build against |
| `migrations/0001_init.sql` | Database schema |
| `docs/04-security.md` | Sandbox and secrets rules |
| `docs/05-testing.md` | Crash matrix and acceptance checks |
| `docs/06-milestones.md` | Build order and gates |
| `docs/07-swarm-prompts.md` | Copy-paste prompts |
| `docs/STATUS.md` | Progress log agents maintain |

## Before the first prompt
1. Copy everything here into an empty repo, including the hidden `.agents/` folder. `git init` and commit.
2. Install Rust (stable), Python 3.12+, Node 22+, Docker.
3. `cp .env.example .env` and fill it in. Never commit `.env`.
4. Create a throwaway GitHub repo for test pull requests, and a fine-grained token limited to that repo (contents + pull requests: write).
5. Open the folder in Antigravity, trust it, then run the prompts in `docs/07-swarm-prompts.md` in order.

## Your job (do not delegate)
- Review every change to `core/crates/engine` and `migrations/`.
- Run the crash tests yourself at each gate. An agent saying "passed" is not evidence.
- Commit after each milestone so a bad swarm run can be thrown away.
