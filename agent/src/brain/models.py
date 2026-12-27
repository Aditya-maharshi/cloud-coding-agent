"""Pydantic v2 models matching POST /v1/decide in contracts/internal.md."""

from __future__ import annotations

from typing import Any

from pydantic import BaseModel, Field


class HistoryEntry(BaseModel):
    step_no: int = Field(ge=0)
    tool: str
    args: dict[str, Any]
    ok: bool
    output: str


class Budget(BaseModel):
    steps_left: int = Field(ge=0)
    tokens_left: int = Field(ge=0)


class DecideRequest(BaseModel):
    run_id: str
    step_no: int = Field(ge=0)
    task: str
    test_command: str | None = None
    history: list[HistoryEntry] = Field(default_factory=list)
    budget: Budget


class TokenUsage(BaseModel):
    input_tokens: int = Field(ge=0)
    output_tokens: int = Field(ge=0)


class DecideResponse(BaseModel):
    thought: str = Field(max_length=500)
    tool: str
    args: dict[str, Any]
    usage: TokenUsage


class HealthResponse(BaseModel):
    status: str = "ok"
