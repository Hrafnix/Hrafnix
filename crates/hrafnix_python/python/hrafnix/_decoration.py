"""Typed foreground and background decoration interfaces over the native bindings."""

from __future__ import annotations

from typing import Literal, NoReturn, final

from . import _internal
from ._copying import DetachedCopy
from ._types import ImageFit

__all__ = ["BackgroundDecoration", "ForegroundDecoration"]


@final
class ForegroundDecoration(DetachedCopy):
    """An editable foreground text or image decoration on a canvas."""

    __slots__ = ("_inner",)
    _inner: _internal.ForegroundDecoration

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError(
            "Use ForegroundDecoration.from_text() or ForegroundDecoration.from_image()"
        )

    @staticmethod
    def _from_native(inner: _internal.ForegroundDecoration) -> ForegroundDecoration:
        decoration = object.__new__(ForegroundDecoration)
        decoration._inner = inner
        return decoration

    @staticmethod
    def from_text(
        id: str,
        position: tuple[int, int],
        dimensions: tuple[int, int],
        text: str,
        font_size: int,
    ) -> ForegroundDecoration:
        """Create a foreground text decoration."""
        return ForegroundDecoration._from_native(
            _internal.ForegroundDecoration.from_text(
                id, position, dimensions, text, font_size
            )
        )

    @staticmethod
    def from_image(
        id: str,
        position: tuple[int, int],
        dimensions: tuple[int, int],
        path: str,
        fit: ImageFit = "contain",
    ) -> ForegroundDecoration:
        """Create a foreground image decoration."""
        return ForegroundDecoration._from_native(
            _internal.ForegroundDecoration.from_image(
                id, position, dimensions, path, fit
            )
        )

    @property
    def id(self) -> str:
        """Return the decoration identifier."""
        return self._inner.id

    @property
    def position(self) -> tuple[int, int]:
        """Return the decoration position in drawing coordinates."""
        return self._inner.position

    @position.setter
    def position(self, value: tuple[int, int]) -> None:
        self._inner.position = value

    @property
    def dimensions(self) -> tuple[int, int]:
        """Return the decoration width and height."""
        return self._inner.dimensions

    @dimensions.setter
    def dimensions(self, value: tuple[int, int]) -> None:
        self._inner.dimensions = value

    @property
    def kind(self) -> Literal["text", "image"]:
        """Return the decoration kind."""
        return self._inner.kind

    @property
    def text(self) -> str | None:
        """Return the text content for text decorations, or None."""
        return self._inner.text

    @text.setter
    def text(self, value: str) -> None:
        self._inner.text = value

    @property
    def font_size(self) -> int | None:
        """Return the font size for text decorations, or None."""
        return self._inner.font_size

    @font_size.setter
    def font_size(self, value: int) -> None:
        self._inner.font_size = value

    @property
    def image_path(self) -> str | None:
        """Return the image path for image decorations, or None."""
        return self._inner.image_path

    @image_path.setter
    def image_path(self, value: str) -> None:
        self._inner.image_path = value

    @property
    def image_fit(self) -> ImageFit | None:
        """Return the image fit mode for image decorations, or None."""
        return self._inner.image_fit

    @image_fit.setter
    def image_fit(self, value: ImageFit) -> None:
        self._inner.image_fit = value

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, ForegroundDecoration):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class BackgroundDecoration(DetachedCopy):
    """An editable background frame decoration on a canvas."""

    __slots__ = ("_inner",)
    _inner: _internal.BackgroundDecoration

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Use BackgroundDecoration.from_frame()")

    @staticmethod
    def _from_native(inner: _internal.BackgroundDecoration) -> BackgroundDecoration:
        decoration = object.__new__(BackgroundDecoration)
        decoration._inner = inner
        return decoration

    @staticmethod
    def from_frame(
        id: str,
        position: tuple[int, int],
        dimensions: tuple[int, int],
    ) -> BackgroundDecoration:
        """Create a background frame decoration."""
        return BackgroundDecoration._from_native(
            _internal.BackgroundDecoration.from_frame(id, position, dimensions)
        )

    @property
    def id(self) -> str:
        """Return the decoration identifier."""
        return self._inner.id

    @property
    def position(self) -> tuple[int, int]:
        """Return the decoration position in drawing coordinates."""
        return self._inner.position

    @position.setter
    def position(self, value: tuple[int, int]) -> None:
        self._inner.position = value

    @property
    def dimensions(self) -> tuple[int, int]:
        """Return the decoration width and height."""
        return self._inner.dimensions

    @dimensions.setter
    def dimensions(self, value: tuple[int, int]) -> None:
        self._inner.dimensions = value

    @property
    def kind(self) -> Literal["frame"]:
        """Return the decoration kind."""
        return self._inner.kind

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, BackgroundDecoration):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
