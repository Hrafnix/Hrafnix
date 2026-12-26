"""Typed datastore value interfaces over the native bindings."""

from __future__ import annotations

from collections.abc import Iterator, Sequence
from typing import NoReturn, final, overload

from . import _internal
from ._copying import DetachedCopy, NotCopyable
from ._types import ItemKind, Scalar

__all__ = ["GlobalSettings", "MapValues", "ParameterValues", "TableValues"]


@final
class TableValues(NotCopyable):
    """An editable view of a table or table-with-units datastore item."""

    __slots__ = ("_inner",)
    _copy_error = "TableValues is bound to its owning values; copy the owner instead"
    _inner: _internal.TableValues

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError(
            "Obtain TableValues through GlobalSettings, ParameterValues, or MapValues"
        )

    @staticmethod
    def _from_native(inner: _internal.TableValues) -> TableValues:
        table = object.__new__(TableValues)
        table._inner = inner
        return table

    def columns(self, /) -> list[str]:
        """Return the table's ordered column keys."""
        return self._inner.columns()

    def rows(self, /) -> list[list[str]]:
        """Return all table rows as lists of cell strings."""
        return self._inner.rows()

    def set_rows(self, /, rows: Sequence[Sequence[Scalar]]) -> None:
        """Replace all table rows."""
        self._inner.set_rows(rows)

    def set_cell(self, /, row: int, column: str, value: Scalar) -> None:
        """Set one cell by row index and column key."""
        self._inner.set_cell(row, column, value)

    def parameter(self, /) -> str:
        """Return the table parameter expression, if configured."""
        return self._inner.parameter()

    def set_parameter(self, /, parameter: str) -> None:
        """Set the table parameter expression."""
        self._inner.set_parameter(parameter)

    def units(self, /, column: str) -> str:
        """Return the selected unit for a column."""
        return self._inner.units(column)

    def allowed_units(self, /, column: str) -> list[str]:
        """Return the allowed units for a column."""
        return self._inner.allowed_units(column)

    def set_units(self, /, column: str, units: str) -> None:
        """Set the display unit for a column."""
        self._inner.set_units(column, units)


@final
class MapValues(NotCopyable):
    """An editable view of a map datastore item."""

    __slots__ = ("_inner",)
    _copy_error = "MapValues is bound to its owning values; copy the owner instead"
    _inner: _internal.MapValues

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Obtain MapValues through GlobalSettings or ParameterValues")

    @staticmethod
    def _from_native(inner: _internal.MapValues) -> MapValues:
        mapping = object.__new__(MapValues)
        mapping._inner = inner
        return mapping

    def keys(self, /) -> list[str]:
        """Return the ordered entry keys in the map."""
        return self._inner.keys()

    def fields(self, /) -> list[str]:
        """Return the field keys defined for each map entry."""
        return self._inner.fields()

    def add_entry(self, /, entry: str) -> None:
        """Add a new map entry initialized with default field values."""
        self._inner.add_entry(entry)

    def remove_entry(self, /, entry: str) -> None:
        """Remove an existing map entry by key."""
        self._inner.remove_entry(entry)

    def value(self, /, entry: str, field: str) -> str:
        """Return the scalar value of a field in an entry."""
        return self._inner.value(entry, field)

    def set_value(self, /, entry: str, field: str, value: Scalar) -> None:
        """Set the scalar value of a field in an entry."""
        self._inner.set_value(entry, field, value)

    def units(self, /, entry: str, field: str) -> str | None:
        """Return the selected unit of a field in an entry, or None."""
        return self._inner.units(entry, field)

    def set_units(self, /, entry: str, field: str, units: str) -> None:
        """Set the display unit of a field in an entry."""
        self._inner.set_units(entry, field, units)

    def table(self, /, entry: str, field: str) -> TableValues:
        """Return an editable view of a nested table field in an entry."""
        return TableValues._from_native(self._inner.table(entry, field))

    def __iter__(self, /) -> Iterator[str]:
        return iter(self._inner)

    def __contains__(self, entry: str, /) -> bool:
        return entry in self._inner

    def __len__(self, /) -> int:
        return len(self._inner)


@final
class GlobalSettings(DetachedCopy):
    """Editable global settings for a Hrafnix model."""

    __slots__ = ("_inner",)
    _inner: _internal.GlobalSettings

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Obtain GlobalSettings through Model")

    @staticmethod
    def _from_native(inner: _internal.GlobalSettings) -> GlobalSettings:
        settings = object.__new__(GlobalSettings)
        settings._inner = inner
        return settings

    def map(self, /, key: str) -> MapValues:
        """Return an editable view of a map setting."""
        return MapValues._from_native(self._inner.map(key))

    def table(self, /, key: str) -> TableValues:
        """Return an editable view of a table setting."""
        return TableValues._from_native(self._inner.table(key))

    def keys(self, /) -> list[str]:
        """Return all setting keys in schema order."""
        return self._inner.keys()

    def item_kind(self, /, key: str) -> ItemKind:
        """Return the item kind for a setting key."""
        return self._inner.item_kind(key)

    def description(self, /, key: str) -> str:
        """Return the description for a setting key."""
        return self._inner.description(key)

    def value(self, /, key: str) -> str:
        """Return the scalar value for a setting key."""
        return self._inner.value(key)

    @overload
    def get(self, /, key: str) -> str | None: ...

    @overload
    def get(self, /, key: str, default: str) -> str: ...

    @overload
    def get(self, /, key: str, default: None) -> str | None: ...

    def get(self, /, key: str, default: str | None = None) -> str | None:
        """Return the scalar value for key, or default if key is absent."""
        return self._inner.get(key, default)

    def set_value(self, /, key: str, value: Scalar) -> None:
        """Set the scalar value for a setting key."""
        self._inner.set_value(key, value)

    def units(self, /, key: str) -> str | None:
        """Return the selected unit for a setting key, or None."""
        return self._inner.units(key)

    def set_units(self, /, key: str, units: str) -> None:
        """Set the display unit for a setting key."""
        self._inner.set_units(key, units)

    def allowed_units(self, /, key: str) -> list[str]:
        """Return the allowed units for a setting key."""
        return self._inner.allowed_units(key)

    def choices(self, /, key: str) -> list[str]:
        """Return the allowed choice keys for a choice setting."""
        return self._inner.choices(key)

    def values(self, /) -> list[str]:
        """Return scalar values in key order."""
        return self._inner.values()

    def items(self, /) -> list[tuple[str, str]]:
        """Return (key, value) pairs for scalar settings in key order."""
        return self._inner.items()

    def to_dict(self, /) -> dict[str, str]:
        """Return scalar settings as a dictionary."""
        return self._inner.to_dict()

    def unit_values(self, /) -> dict[str, str]:
        """Return selected units keyed by setting key."""
        return self._inner.unit_values()

    def reset_item(self, /, key: str) -> None:
        """Reset one setting to its default value."""
        self._inner.reset_item(key)

    def reset_to_defaults(self, /) -> None:
        """Reset all settings to their default values."""
        self._inner.reset_to_defaults()

    def __getitem__(self, key: str, /) -> str:
        return self._inner[key]

    def __setitem__(self, key: str, value: Scalar, /) -> None:
        self._inner[key] = value

    def __iter__(self, /) -> Iterator[str]:
        return iter(self._inner)

    def __contains__(self, key: str, /) -> bool:
        return key in self._inner

    def __len__(self, /) -> int:
        return len(self._inner)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, GlobalSettings):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class ParameterValues(DetachedCopy):
    """Editable parameter values for a placed component instance."""

    __slots__ = ("_inner",)
    _inner: _internal.ParameterValues

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Obtain ParameterValues through ComponentInstance")

    @staticmethod
    def _from_native(inner: _internal.ParameterValues) -> ParameterValues:
        params = object.__new__(ParameterValues)
        params._inner = inner
        return params

    def map(self, /, key: str) -> MapValues:
        """Return an editable view of a map parameter."""
        return MapValues._from_native(self._inner.map(key))

    def table(self, /, key: str) -> TableValues:
        """Return an editable view of a table parameter."""
        return TableValues._from_native(self._inner.table(key))

    def keys(self, /) -> list[str]:
        """Return all parameter keys in schema order."""
        return self._inner.keys()

    def item_kind(self, /, key: str) -> ItemKind:
        """Return the item kind for a parameter key."""
        return self._inner.item_kind(key)

    def description(self, /, key: str) -> str:
        """Return the description for a parameter key."""
        return self._inner.description(key)

    def value(self, /, key: str) -> str:
        """Return the scalar value for a parameter key."""
        return self._inner.value(key)

    @overload
    def get(self, /, key: str) -> str | None: ...

    @overload
    def get(self, /, key: str, default: str) -> str: ...

    @overload
    def get(self, /, key: str, default: None) -> str | None: ...

    def get(self, /, key: str, default: str | None = None) -> str | None:
        """Return the scalar value for key, or default if key is absent."""
        return self._inner.get(key, default)

    def set_value(self, /, key: str, value: Scalar) -> None:
        """Set the scalar value for a parameter key."""
        self._inner.set_value(key, value)

    def units(self, /, key: str) -> str | None:
        """Return the selected unit for a parameter key, or None."""
        return self._inner.units(key)

    def set_units(self, /, key: str, units: str) -> None:
        """Set the display unit for a parameter key."""
        self._inner.set_units(key, units)

    def allowed_units(self, /, key: str) -> list[str]:
        """Return the allowed units for a parameter key."""
        return self._inner.allowed_units(key)

    def choices(self, /, key: str) -> list[str]:
        """Return the allowed choice keys for a choice parameter."""
        return self._inner.choices(key)

    def values(self, /) -> list[str]:
        """Return scalar values in key order."""
        return self._inner.values()

    def items(self, /) -> list[tuple[str, str]]:
        """Return (key, value) pairs for scalar parameters in key order."""
        return self._inner.items()

    def to_dict(self, /) -> dict[str, str]:
        """Return scalar parameters as a dictionary."""
        return self._inner.to_dict()

    def unit_values(self, /) -> dict[str, str]:
        """Return selected units keyed by parameter key."""
        return self._inner.unit_values()

    def reset_item(self, /, key: str) -> None:
        """Reset one parameter to its default value."""
        self._inner.reset_item(key)

    def reset_to_defaults(self, /) -> None:
        """Reset all parameters to their default values."""
        self._inner.reset_to_defaults()

    def __getitem__(self, key: str, /) -> str:
        return self._inner[key]

    def __setitem__(self, key: str, value: Scalar, /) -> None:
        self._inner[key] = value

    def __iter__(self, /) -> Iterator[str]:
        return iter(self._inner)

    def __contains__(self, key: str, /) -> bool:
        return key in self._inner

    def __len__(self, /) -> int:
        return len(self._inner)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, ParameterValues):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
