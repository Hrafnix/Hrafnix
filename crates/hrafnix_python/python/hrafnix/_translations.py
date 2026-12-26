"""Typed document translation interface over the native bindings."""

from __future__ import annotations

from collections.abc import Mapping
from typing import final

from . import _internal
from ._copying import DetachedCopy

__all__ = ["Translations"]


@final
class Translations(DetachedCopy):
    """Editable source language and translation entries for a document."""

    __slots__ = ("_inner",)
    _inner: _internal.Translations

    def __init__(
        self,
        language: str,
        entries: Mapping[str, Mapping[str, str]] | None = None,
    ) -> None:
        self._inner = _internal.Translations(language, entries)

    @staticmethod
    def _from_native(inner: _internal.Translations) -> Translations:
        translations = object.__new__(Translations)
        translations._inner = inner
        return translations

    @property
    def language(self) -> str:
        """Return the document's source language code."""
        return self._inner.language

    @language.setter
    def language(self, value: str) -> None:
        self._inner.language = value

    @property
    def entries(self) -> Mapping[str, Mapping[str, str]]:
        """Return translation entries keyed by source text then target language."""
        return self._inner.entries

    @entries.setter
    def entries(self, value: Mapping[str, Mapping[str, str]]) -> None:
        self._inner.entries = value

    def set_entry(
        self, /, source_text: str, target_language: str, translated_text: str
    ) -> None:
        """Set or replace one translated string."""
        self._inner.set_entry(source_text, target_language, translated_text)

    def remove_entry(self, /, source_text: str, target_language: str) -> bool:
        """Remove one translated string and return whether it existed."""
        return self._inner.remove_entry(source_text, target_language)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Translations):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
