# Architecture

```mermaid
flowchart LR
  W[React web] -->|REST + SSE| A[Axum API]
  A --> P[(PostgreSQL)]
  A -.wake.-> R[(Redis)]
  K[Rust worker] --> P
  R -.wake.-> K
  K -->|/v1/decide| B[Python brain] --> L[LLM API]
  K -->|Docker API| S[Sandbox container]
  K -->|push, PR| G[GitHub]
```

| Part | Choice | Owns |
|---|---|---|
| API | Rust, Axum, Tokio, SQLx | Auth, requests, SSE |
| Worker | Same binary, `server worker` | Run loop, leases, sandbox, git |
| Brain | Python, FastAPI | Prompting, parsing the next action |
| Web | React, TypeScript, Vite | Display, approvals |
| DB | PostgreSQL 17 | All state |
| Redis | Wake-up and live-event notification | Nothing durable |
| Sandbox | Docker via `bollard` | Untrusted execution |

## Decisions
1. **Postgres is the queue of record.** Workers claim with `FOR UPDATE SKIP LOCKED` and poll every 2 s. Redis pub/sub only shortens the wait. A lost message causes delay, never loss.
2. **Own durable engine, no Temporal.** Building it is the point of the project. Cost: you must test it hard.
3. **Brain is stateless.** One place holds state, so recovery is one code path. Python can be restarted anytime.
4. **SSE, not WebSocket.** Traffic is one-way and `Last-Event-ID` maps to event `seq`.
5. **Git lives outside the sandbox.** The control plane keeps a bare repo per run and copies a tree into the workspace with no `.git`. Untrusted code cannot alter history or hooks.
6. **Fresh workspace per lease.** Every claim rebuilds from the last checkpoint. Slower, but a stale worker cannot corrupt the current one.
7. **One agent loop per run.** Parallelism is across runs.

## Do not add now
Kafka, Kubernetes, vector DB, LangChain or other agent frameworks, microservices beyond these, an ORM.

## Deployment
Develop locally. "Cloud" for v1 is one Linux VM: Postgres and Redis via Compose, api, worker and brain as services, TLS reverse proxy in front of api and web only.
