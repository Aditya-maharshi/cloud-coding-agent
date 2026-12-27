"""FastAPI application for the stateless Python decision brain."""

from __future__ import annotations

import hmac
import os

from fastapi import FastAPI, Header, HTTPException, status

from brain.models import DecideRequest, DecideResponse, HealthResponse
from brain.provider import FakeProvider, LLMProvider


def _resolve_shared_secret(explicit: str | None) -> str:
    if explicit is not None:
        return explicit
    return os.environ.get("AGENT_SHARED_SECRET", "")


def create_app(
    provider: LLMProvider | None = None,
    shared_secret: str | None = None,
) -> FastAPI:
    app = FastAPI(title="Cloud Agent Brain", version="0.1.0")
    active_provider: LLMProvider = provider if provider is not None else FakeProvider()

    @app.get("/healthz", response_model=HealthResponse)
    async def healthz() -> HealthResponse:
        return HealthResponse(status="ok")

    @app.post("/v1/decide", response_model=DecideResponse)
    async def decide(
        request: DecideRequest,
        x_agent_secret: str | None = Header(default=None, alias="X-Agent-Secret"),
    ) -> DecideResponse:
        expected = _resolve_shared_secret(shared_secret)
        if not expected or x_agent_secret is None or not hmac.compare_digest(
            x_agent_secret, expected
        ):
            raise HTTPException(
                status_code=status.HTTP_401_UNAUTHORIZED,
                detail="invalid or missing X-Agent-Secret",
            )
        return await active_provider.decide(request)

    return app


app = create_app()
