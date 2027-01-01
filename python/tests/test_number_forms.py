"""The public name selects the catalog's number form from its real arguments."""

from fractions import Fraction

import pytest

import pyrmathenergybasic as energy


def test_exact_integer_and_fraction() -> None:
    """Given exact inputs, when an exact form runs, then its result stays exact."""
    result = energy.balance_point(21, 600, 200)
    assert isinstance(result, Fraction)
    assert result == Fraction(18)
    assert energy.balance_point(Fraction(21), Fraction(1, 3), Fraction(2)) == Fraction(125, 6)


def test_large_rounded_integer() -> None:
    """Given 2**53+1, when a rounded form runs, then it refuses lost bits."""
    with pytest.raises((ValueError, OverflowError)):
        energy.hdd_mean(0, 2**53 + 1, 18)
