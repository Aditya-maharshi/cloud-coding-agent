"""Unit tests for calc.py (stdlib unittest only)."""

import unittest

from calc import add, average, divide, multiply, subtract


class TestCalc(unittest.TestCase):
    def test_add(self) -> None:
        self.assertEqual(add(2, 3), 5)

    def test_subtract(self) -> None:
        self.assertEqual(subtract(10, 4), 6)

    def test_multiply(self) -> None:
        self.assertEqual(multiply(3, 7), 21)

    def test_divide(self) -> None:
        self.assertEqual(divide(10, 2), 5.0)

    def test_divide_by_zero(self) -> None:
        with self.assertRaises(ValueError):
            divide(1, 0)

    def test_average(self) -> None:
        self.assertAlmostEqual(average([2, 4, 6]), 4.0)


if __name__ == "__main__":
    unittest.main()
