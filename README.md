![Cloud Coding Agent — Durable Autonomous Coding Execution Engine](./docs/assets/banner.svg)

<p align="center">
  <img src="https://img.shields.io/badge/Rust-Workspace-161B22?style=flat-square&logo=rust&logoColor=58A6FF&labelColor=0D1117" alt="Rust" />
  <img src="https://img.shields.io/badge/Python-3.12%20FastAPI-161B22?style=flat-square&logo=python&logoColor=58A6FF&labelColor=0D1117" alt="Python" />
  <img src="https://img.shields.io/badge/PostgreSQL-17%20%2B%20Redis-161B22?style=flat-square&logo=postgresql&logoColor=BC8CFF&labelColor=0D1117" alt="PostgreSQL and Redis" />
  <img src="https://img.shields.io/badge/Status-M0%20Scaffold-161B22?style=flat-square&color=BC8CFF&labelColor=0D1117" alt="M0 Scaffold" />
</p>

# Cloud Coding Agent

A durable cloud coding agent control plane designed to execute repository tasks inside isolated containers, survive process crashes at any step, request human approval, and open pull requests.

> **Current Status (M0 Scaffold):** This repository is in early-stage development (**Milestone M0 complete**). The Rust workspace domain model, trait boundaries, compile-time `failpoint!` crash-injection harness, PostgreSQL schema and SQLx migration runner, FastAPI brain skeleton, non-root sandbox image, React UI shell, and 4-job CI pipeline are implemented and green. Runtime execution (`api`, `worker`, `PgStore`, `Engine`, `Sandbox`, `GitHost`, and live UI views) is scheduled for Milestones M1–M6. See [docs/STATUS.md](./docs/STATUS.md).

## Architecture (Target & Scaffolded Boundaries)

```mermaid
flowchart LR
    Web["web — React 19 Control Plane UI"]
    ServerAPI["core/crates/server (api) — HTTP + SSE"]
    PG["PostgreSQL 17 (SQLx Durable State)"]
    Redis["Redis 7 (Event Stream)"]
    Worker["core/crates/engine (worker + failpoints)"]
    Brain["agent — FastAPI Stateless Decision Brain"]
    Sandbox["sandbox — Non-Root Docker Container"]
    GitHost["githost — GitHub PR Integration"]

    Web --> ServerAPI
    ServerAPI --> PG
    ServerAPI --> Redis
    Worker --> PG
    Worker -- "POST /v1/decide (X-Agent-Secret)" --> Brain
    Worker --> Sandbox
    Worker --> GitHost
```

## What Is Implemented Today (M0)

- **`core/crates/domain`:** Typed domain models, tool schemas, and core service traits (`Store`, `Brain`, `Sandbox`, `GitHost`) with serialization unit tests.
- **`core/crates/engine`:** Feature-gated `failpoint!` macro (`--features failpoints`) for deterministic crash-recovery testing and `Engine` struct wiring.
- **`core/crates/store` & `migrations/0001_init.sql`:** Embedded SQLx migration runner (`sqlx::migrate!`) and `PgStore` struct.
- **`core/crates/server`:** CLI with working `migrate` subcommand (`api` and `worker` subcommands are scaffolded stubs pending M1/M4).
- **`agent/`:** Stateless Python FastAPI service (`/healthz`, `/v1/decide`) with fail-closed constant-time `X-Agent-Secret` verification (`hmac.compare_digest`), `FakeProvider`, and `pytest` coverage.
- **`sandbox/Dockerfile`:** Minimal Python 3.12 non-root (`USER sandbox`, UID 1000) execution container.
- **`web/`:** React 19 + TypeScript + Vite skeleton with API contract types (`web/src/types/api.ts`).
- **`tests/fixtures/buggy-calc/`:** Deterministic fixture repository with an intentional failing test for future end-to-end agent runs.

## Tech Stack

- **Core Control Plane (`core/`):** Rust workspace (`domain`, `engine`, `store`, `sandbox`, `githost`, `server`), SQLx, Clap, Tokio, `thiserror`, `anyhow`, `tracing`
- **Decision Brain (`agent/`):** Python 3.12+, FastAPI, Pydantic, `ruff`, `mypy`, `pytest`
- **Web UI (`web/`):** React 19, TypeScript, Vite 6
- **Infrastructure:** PostgreSQL 17, Redis 7, Docker, GitHub Actions CI

## Project Structure

```text
.
├── core/
│   ├── Cargo.toml
│   └── crates/
│       ├── domain/         # Domain types, tools, and service traits
│       ├── engine/         # Durable execution engine & failpoint! macro
│       ├── store/          # SQLx migration runner & PgStore
│       ├── sandbox/        # Sandbox crate stub
│       ├── githost/        # Git host crate stub
│       └── server/         # CLI binary (migrate, api, worker)
├── agent/                  # Python FastAPI stateless decision brain
├── sandbox/Dockerfile      # Non-root container image (cca-sandbox)
├── web/                    # React + TypeScript control plane skeleton
├── migrations/0001_init.sql
├── tests/fixtures/buggy-calc/
├── contracts/              # API and internal service contracts
├── docs/                   # Product, architecture, durability, security, testing, milestones, STATUS.md
├── docker-compose.yml
└── Makefile
```

## Prerequisites

- Rust (stable toolchain with `rustfmt` and `clippy`)
- Python 3.12+
- Node.js 22+ and `npm`
- Docker & Docker Compose

## Local Setup and Verification

1. Copy `.env.example` to `.env`:

```bash
cp .env.example .env
```

2. Start PostgreSQL 17 and Redis 7, then apply migrations:

```bash
docker compose up -d
cargo run --manifest-path core/Cargo.toml --bin server -- migrate
```

3. Run all verification checks (matching `.github/workflows/ci.yml`):

```bash
# Rust
cd core && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test

# Python brain
cd agent && pip install -e ".[dev]" && ruff check src tests && mypy src tests && pytest

# Web UI
cd web && npm ci && npm run typecheck && npm run build

# Sandbox container image
docker build -t cca-sandbox:latest sandbox/
```

## Roadmap

Planned milestones are tracked in [docs/06-milestones.md](./docs/06-milestones.md) and [docs/STATUS.md](./docs/STATUS.md):
- **M1:** `PgStore` implementation, durable worker loop, and failpoint crash-recovery tests.
- **M2–M3:** Isolated Docker sandbox runner, real LLM provider in `agent/`, and GitHub PR integration (`githost`).
- **M4–M6:** Axum HTTP + SSE API, approval workflow, and interactive React dashboard.
