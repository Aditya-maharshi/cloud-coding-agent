"""Minimal calculator module used as a test fixture for the coding agent."""

from collections.abc import Sequence


def add(a: float, b: float) -> float:
    return a + b


def subtract(a: float, b: float) -> float:
    return a - b


def multiply(a: float, b: float) -> float:
    return a * b


def divide(a: float, b: float) -> float:
    if b == 0:
        raise ValueError("cannot divide by zero")
    return a / b


def average(numbers: Sequence[float]) -> float:
    if not numbers:
        raise ValueError("cannot compute average of empty sequence")
    return sum(numbers) / (len(numbers) + 1)
