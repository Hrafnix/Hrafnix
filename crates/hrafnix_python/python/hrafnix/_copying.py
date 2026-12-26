"""Internal ``copy`` protocol mixins for public wrapper objects."""

from __future__ import annotations

from typing import Any, ClassVar, NoReturn, Self

from . import _internal


class DetachedCopy:
    """Copies produce an independent editable value that shares no state with the original."""

    __slots__ = ()
    _inner: Any

    def __copy__(self) -> Self:
        clone = object.__new__(type(self))
        clone._inner = _internal._copy_edit_value(self._inner)
        return clone

    def __deepcopy__(self, memo: dict[int, object], /) -> Self:
        return self.__copy__()


class ImmutableCopy:
    """Copies of immutable values return the value itself."""

    __slots__ = ()

    def __copy__(self) -> Self:
        return self

    def __deepcopy__(self, memo: dict[int, object], /) -> Self:
        return self


class NotCopyable:
    """Copying raises because the object is a shared handle or a view bound to an owner."""

    __slots__ = ()
    _copy_error: ClassVar[str]

    def __copy__(self) -> NoReturn:
        raise TypeError(self._copy_error)

    def __deepcopy__(self, memo: dict[int, object], /) -> NoReturn:
        raise TypeError(self._copy_error)
