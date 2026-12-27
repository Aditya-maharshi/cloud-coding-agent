.PHONY: up down migrate check crash dev sandbox-image

DATABASE_URL ?= postgres://agent:agent@localhost:5432/agent
export DATABASE_URL

up:
	docker compose up -d
	@echo "Waiting for Postgres to be healthy..."
	@i=0; until docker compose exec -T postgres pg_isready -U agent -d agent >/dev/null 2>&1; do \
		i=$$((i + 1)); \
		if [ "$$i" -ge 30 ]; then \
			echo "Postgres did not become healthy in time" >&2; \
			exit 1; \
		fi; \
		sleep 1; \
	done
	$(MAKE) migrate

down:
	docker compose down

migrate:
	cd core && cargo run --bin server -- migrate

check:
	cd core && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
	cd agent && ruff check src tests && mypy src tests && pytest
	cd web && npm run typecheck && npm run build

crash:
	@if [ -f core/crates/engine/tests/crash.rs ]; then \
		cd core && cargo test --features failpoints --test crash; \
	else \
		echo "M1 crash-recovery suite is not yet added."; \
	fi

dev:
	@echo "Run the 4 local services in separate terminals (with .env loaded):"
	@echo "  API:    cd core && cargo run --bin server -- api"
	@echo "  Worker: cd core && cargo run --bin server -- worker"
	@echo "  Agent:  cd agent && uvicorn brain.main:app --host 127.0.0.1 --port 8001 --reload"
	@echo "  Web:    cd web && npm run dev"

sandbox-image:
	docker build -t cca-sandbox:latest sandbox/
