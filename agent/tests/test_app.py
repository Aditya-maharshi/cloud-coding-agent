"""Tests for the FastAPI brain skeleton."""

from __future__ import annotations

import pytest
from fastapi.testclient import TestClient
from pydantic import ValidationError

from brain.main import create_app
from brain.models import DecideResponse, TokenUsage
from brain.provider import FakeProvider

TEST_SECRET = "test-shared-secret"


def _sample_payload(step_no: int = 0) -> dict[str, object]:
    return {
        "run_id": "run-123",
        "step_no": step_no,
        "task": "Fix the failing unit test",
        "test_command": "pytest",
        "history": [],
        "budget": {"steps_left": 60, "tokens_left": 500000},
    }


def test_healthz_returns_ok() -> None:
    client = TestClient(create_app(provider=FakeProvider(), shared_secret=TEST_SECRET))
    response = client.get("/healthz")
    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


def test_decide_missing_secret_returns_401() -> None:
    client = TestClient(create_app(provider=FakeProvider(), shared_secret=TEST_SECRET))
    response = client.post("/v1/decide", json=_sample_payload())
    assert response.status_code == 401


def test_decide_wrong_secret_returns_401() -> None:
    client = TestClient(create_app(provider=FakeProvider(), shared_secret=TEST_SECRET))
    response = client.post(
        "/v1/decide",
        json=_sample_payload(),
        headers={"X-Agent-Secret": "wrong-secret"},
    )
    assert response.status_code == 401


def test_decide_unconfigured_secret_fails_closed() -> None:
    client = TestClient(create_app(provider=FakeProvider(), shared_secret=""))
    response = client.post(
        "/v1/decide",
        json=_sample_payload(),
        headers={"X-Agent-Secret": ""},
    )
    assert response.status_code == 401


def test_decide_valid_request_with_default_fake_provider() -> None:
    client = TestClient(create_app(provider=FakeProvider(), shared_secret=TEST_SECRET))
    response = client.post(
        "/v1/decide",
        json=_sample_payload(step_no=0),
        headers={"X-Agent-Secret": TEST_SECRET},
    )
    assert response.status_code == 200
    body = DecideResponse.model_validate(response.json())
    assert body.tool == "set_plan"
    assert body.usage.input_tokens > 0
    assert body.usage.output_tokens > 0


def test_decide_valid_request_with_scripted_fake_provider() -> None:
    scripted = DecideResponse(
        thought="Read the failing test file.",
        tool="read_file",
        args={"path": "tests/test_calc.py", "start_line": 1, "end_line": 40},
        usage=TokenUsage(input_tokens=42, output_tokens=17),
    )
    provider = FakeProvider(script=[scripted])
    client = TestClient(create_app(provider=provider, shared_secret=TEST_SECRET))
    response = client.post(
        "/v1/decide",
        json=_sample_payload(step_no=1),
        headers={"X-Agent-Secret": TEST_SECRET},
    )
    assert response.status_code == 200
    assert response.json() == scripted.model_dump()


def test_decide_response_enforces_thought_max_length() -> None:
    with pytest.raises(ValidationError):
        DecideResponse(
            thought="x" * 501,
            tool="list_files",
            args={"path": "."},
            usage=TokenUsage(input_tokens=10, output_tokens=5),
        )
