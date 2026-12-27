"""LLM provider protocol and scripted FakeProvider for deterministic testing."""

from __future__ import annotations

import os
from collections.abc import Sequence
from typing import Protocol

from brain.models import DecideRequest, DecideResponse, TokenUsage


class LLMProvider(Protocol):
    """Contract implemented by real LLM providers and FakeProvider."""

    async def decide(self, request: DecideRequest) -> DecideResponse: ...


def configured_model_name() -> str:
    """Return the model name configured via LLM_MODEL (never hardcoded)."""
    return os.environ.get("LLM_MODEL", "")


class FakeProvider:
    """Scripted provider used in tests and offline development.

    Never calls a paid API and never hardcodes a model name.
    """

    def __init__(
        self,
        script: Sequence[DecideResponse] | None = None,
        model: str | None = None,
    ) -> None:
        self._script: list[DecideResponse] = list(script) if script is not None else []
        self._index = 0
        self.model: str = model if model is not None else configured_model_name()

    async def decide(self, request: DecideRequest) -> DecideResponse:
        if self._script:
            idx = min(self._index, len(self._script) - 1)
            self._index += 1
            return self._script[idx]

        if request.step_no == 0:
            return DecideResponse(
                thought="Inspect repository layout and establish a short plan.",
                tool="set_plan",
                args={"items": ["Inspect files", "Fix issue", "Verify tests"]},
                usage=TokenUsage(input_tokens=100, output_tokens=30),
            )

        return DecideResponse(
            thought="Complete the task and hand off for verification.",
            tool="finish",
            args={
                "commit_message": f"Complete task for run {request.run_id}",
                "pr_title": "Automated fix",
                "pr_body": "Completed by FakeProvider.",
            },
            usage=TokenUsage(input_tokens=120, output_tokens=40),
        )
