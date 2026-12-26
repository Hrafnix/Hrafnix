"""Internal helpers for validating and unwrapping public wrapper objects."""

from __future__ import annotations

from collections.abc import Sequence
from typing import Protocol, TypeVar

_InnerT = TypeVar("_InnerT", covariant=True)


class _Wrapper(Protocol[_InnerT]):
    @property
    def _inner(self) -> _InnerT: ...


def unwrap(value: object, expected: type[_Wrapper[_InnerT]]) -> _InnerT:
    """Return the native object from ``value``, raising ``TypeError`` on mismatch."""
    if not isinstance(value, expected):
        raise TypeError(f"expected {expected.__name__}, got {type(value).__name__}")
    return value._inner


def unwrap_sequence(
    values: Sequence[object], expected: type[_Wrapper[_InnerT]]
) -> list[_InnerT]:
    """Validate and unwrap each item in a sequence of public wrapper objects."""
    return [unwrap(item, expected) for item in values]
