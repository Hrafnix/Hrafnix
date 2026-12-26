"""Typed diagnostic and error interfaces over the native bindings."""

from __future__ import annotations

from collections.abc import Sequence
from typing import NoReturn, final

from . import _internal
from ._copying import ImmutableCopy
from ._types import DiagnosticLevel

__all__ = ["Diagnostic", "HrafnixError"]


@final
class Diagnostic(ImmutableCopy):
    """A validation diagnostic with its severity, location, and translated text."""

    __slots__ = ("_inner",)
    _inner: _internal.Diagnostic

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Diagnostic instances are returned by Hrafnix operations")

    @staticmethod
    def _from_native(inner: _internal.Diagnostic) -> Diagnostic:
        diagnostic = object.__new__(Diagnostic)
        diagnostic._inner = inner
        return diagnostic

    @property
    def key(self) -> str:
        """Return the stable translation key."""
        return self._inner.key

    @property
    def level(self) -> DiagnosticLevel:
        """Return the diagnostic severity level."""
        return self._inner.level

    @property
    def category(self) -> str:
        """Return the diagnostic category."""
        return self._inner.category

    @property
    def message(self) -> str:
        """Return the English diagnostic text, or the key if untranslated."""
        return self._inner.message

    @property
    def occurrence_count(self) -> int:
        """Return the number of occurrences represented by this diagnostic."""
        return self._inner.occurrence_count

    @property
    def file_path(self) -> str | None:
        """Return the associated file path, if known."""
        return self._inner.file_path

    @property
    def object_path(self) -> str | None:
        """Return the associated object path, if known."""
        return self._inner.object_path

    @property
    def item_path(self) -> str | None:
        """Return the associated item path, if known."""
        return self._inner.item_path

    @property
    def extra_detail(self) -> str | None:
        """Return additional diagnostic detail, if available."""
        return self._inner.extra_detail

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Diagnostic):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


class HrafnixError(Exception):
    """A Hrafnix design operation failed."""

    diagnostics: list[Diagnostic]

    def __init__(self, message: str, diagnostics: Sequence[Diagnostic] = ()) -> None:
        super().__init__(message)
        self.diagnostics = list(diagnostics)

    @staticmethod
    def _from_native(
        message: str, diagnostics: Sequence[_internal.Diagnostic]
    ) -> HrafnixError:
        return HrafnixError(
            message,
            [Diagnostic._from_native(item) for item in diagnostics],
        )
