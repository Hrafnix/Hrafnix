"""Typed declarative constraint interface over the native bindings."""

from __future__ import annotations

from typing import final

from . import _internal
from ._copying import DetachedCopy

__all__ = ["Constraint"]


@final
class Constraint(DetachedCopy):
    """A declarative validation constraint with an expression and error message."""

    __slots__ = ("_inner",)
    _inner: _internal.Constraint

    def __init__(self, expression: str, message: str) -> None:
        self._inner = _internal.Constraint(expression, message)

    @staticmethod
    def _from_native(inner: _internal.Constraint) -> Constraint:
        constraint = object.__new__(Constraint)
        constraint._inner = inner
        return constraint

    @property
    def expression(self) -> str:
        """Return the boolean constraint expression."""
        return self._inner.expression

    @expression.setter
    def expression(self, value: str) -> None:
        self._inner.expression = value

    @property
    def message(self) -> str:
        """Return the error message shown when the constraint is violated."""
        return self._inner.message

    @message.setter
    def message(self, value: str) -> None:
        self._inner.message = value

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Constraint):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
