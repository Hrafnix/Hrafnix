"""Typed parameter and variable definition interfaces over the native bindings."""

from __future__ import annotations

from collections.abc import Sequence
from typing import NoReturn, final

from . import _internal
from ._copying import ImmutableCopy
from ._types import ColumnRequirement, ItemKind
from ._unwrap import unwrap_sequence

_IntegerBound = tuple[int, bool]
_NumberBound = tuple[float, bool]
_MapDefault = str | list[list[str]]

__all__ = ["ParameterDefinition", "VariableDefinition"]


@final
class ParameterDefinition(ImmutableCopy):
    """An immutable compile-time parameter definition."""

    __slots__ = ("_inner",)
    _inner: _internal.ParameterDefinition

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Use a ParameterDefinition factory method")

    @staticmethod
    def _from_native(inner: _internal.ParameterDefinition) -> ParameterDefinition:
        definition = object.__new__(ParameterDefinition)
        definition._inner = inner
        return definition

    @staticmethod
    def string(key: str, description: str, default: str = "") -> ParameterDefinition:
        """Create a string parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.string(key, description, default)
        )

    @staticmethod
    def boolean(
        key: str,
        description: str,
        default: str = "false",
        *,
        true_description: str = "True",
        false_description: str = "False",
    ) -> ParameterDefinition:
        """Create a boolean parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.boolean(
                key,
                description,
                default,
                true_description=true_description,
                false_description=false_description,
            )
        )

    @staticmethod
    def choice(
        key: str, description: str, choices: Sequence[tuple[str, str]], default: str
    ) -> ParameterDefinition:
        """Create a choice parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.choice(key, description, choices, default)
        )

    @staticmethod
    def file(
        key: str,
        description: str,
        default: str = "",
        *,
        extension_filter: str = "",
        is_input: bool = False,
    ) -> ParameterDefinition:
        """Create a file parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.file(
                key,
                description,
                default,
                extension_filter=extension_filter,
                is_input=is_input,
            )
        )

    @staticmethod
    def folder(
        key: str, description: str, default: str = "", *, is_input: bool = False
    ) -> ParameterDefinition:
        """Create a folder parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.folder(
                key, description, default, is_input=is_input
            )
        )

    @staticmethod
    def integer(
        key: str,
        description: str,
        default: str = "0",
        *,
        minimum: _IntegerBound | None = None,
        maximum: _IntegerBound | None = None,
    ) -> ParameterDefinition:
        """Create an integer parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.integer(
                key, description, default, minimum=minimum, maximum=maximum
            )
        )

    @staticmethod
    def number(
        key: str,
        description: str,
        default: str = "0.0",
        *,
        minimum: _NumberBound | None = None,
        maximum: _NumberBound | None = None,
    ) -> ParameterDefinition:
        """Create a floating-point parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.number(
                key, description, default, minimum=minimum, maximum=maximum
            )
        )

    @staticmethod
    def number_with_units(
        key: str,
        description: str,
        preferred_unit: str,
        default: str = "0.0",
        *,
        minimum: _NumberBound | None = None,
        maximum: _NumberBound | None = None,
    ) -> ParameterDefinition:
        """Create a numeric parameter definition with units."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.number_with_units(
                key,
                description,
                preferred_unit,
                default,
                minimum=minimum,
                maximum=maximum,
            )
        )

    @staticmethod
    def unit(
        key: str, description: str, family_unit: str, default: str | None = None
    ) -> ParameterDefinition:
        """Create a unit-selection parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.unit(key, description, family_unit, default)
        )

    @staticmethod
    def separator(key: str, description: str) -> ParameterDefinition:
        """Create a UI separator definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.separator(key, description)
        )

    @staticmethod
    def table(
        key: str,
        description: str,
        columns: Sequence[ParameterDefinition],
        *,
        default_rows: Sequence[Sequence[str]] | None = None,
        requirements: dict[str, ColumnRequirement] | None = None,
    ) -> ParameterDefinition:
        """Create a table parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.table(
                key,
                description,
                unwrap_sequence(columns, ParameterDefinition),
                default_rows=default_rows,
                requirements=requirements,
            )
        )

    @staticmethod
    def table_with_units(
        key: str,
        description: str,
        columns: Sequence[ParameterDefinition],
        *,
        default_rows: Sequence[Sequence[str]] | None = None,
        requirements: dict[str, ColumnRequirement] | None = None,
    ) -> ParameterDefinition:
        """Create a table parameter definition with per-column units."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.table_with_units(
                key,
                description,
                unwrap_sequence(columns, ParameterDefinition),
                default_rows=default_rows,
                requirements=requirements,
            )
        )

    @staticmethod
    def map(
        key: str,
        description: str,
        fields: Sequence[ParameterDefinition],
        *,
        default_entries: dict[str, Sequence[str | Sequence[Sequence[str]]]]
        | None = None,
    ) -> ParameterDefinition:
        """Create a map parameter definition."""
        return ParameterDefinition._from_native(
            _internal.ParameterDefinition.map(
                key,
                description,
                unwrap_sequence(fields, ParameterDefinition),
                default_entries=default_entries,
            )
        )

    @property
    def key(self) -> str:
        """Return the parameter key."""
        return self._inner.key

    @property
    def kind(self) -> ItemKind:
        """Return the parameter item kind."""
        return self._inner.kind

    @property
    def description(self) -> str:
        """Return the parameter description."""
        return self._inner.description

    @property
    def default(self) -> str | None:
        """Return the default scalar value, if applicable."""
        return self._inner.default

    @property
    def bounds(
        self,
    ) -> (
        tuple[_IntegerBound | None, _IntegerBound | None]
        | tuple[_NumberBound | None, _NumberBound | None]
        | None
    ):
        """Return numeric min/max bounds, if applicable."""
        return self._inner.bounds

    @property
    def unit_id(self) -> str | None:
        """Return the unit identifier, if applicable."""
        return self._inner.unit_id

    @property
    def boolean_labels(self) -> tuple[str, str] | None:
        """Return (true, false) labels for boolean definitions, or None."""
        return self._inner.boolean_labels

    @property
    def choices(self) -> list[tuple[str, str]] | None:
        """Return (value, label) pairs for choice definitions, or None."""
        return self._inner.choices

    @property
    def is_input(self) -> bool | None:
        """Return whether a file or folder definition is an input, or None."""
        return self._inner.is_input

    @property
    def extension_filter(self) -> str | None:
        """Return the file extension filter, if applicable."""
        return self._inner.extension_filter

    @property
    def fields(self) -> list[ParameterDefinition] | None:
        """Return nested field definitions for map definitions, or None."""
        raw = self._inner.fields
        if raw is None:
            return None
        return [ParameterDefinition._from_native(item) for item in raw]

    @property
    def default_entries(self) -> dict[str, list[_MapDefault]] | None:
        """Return default map entries, if applicable."""
        return self._inner.default_entries

    @property
    def columns(self) -> list[ParameterDefinition] | None:
        """Return column definitions for table definitions, or None."""
        raw = self._inner.columns
        if raw is None:
            return None
        return [ParameterDefinition._from_native(item) for item in raw]

    @property
    def requirements(self) -> dict[str, ColumnRequirement] | None:
        """Return column monotonicity requirements for table definitions, or None."""
        return self._inner.requirements

    @property
    def default_rows(self) -> list[list[str]] | None:
        """Return default table rows, if applicable."""
        return self._inner.default_rows

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, ParameterDefinition):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class VariableDefinition(ImmutableCopy):
    """An immutable simulation variable definition."""

    __slots__ = ("_inner",)
    _inner: _internal.VariableDefinition

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError(
            "VariableDefinition instances are returned by Hrafnix operations"
        )

    @staticmethod
    def _from_native(inner: _internal.VariableDefinition) -> VariableDefinition:
        definition = object.__new__(VariableDefinition)
        definition._inner = inner
        return definition

    @property
    def key(self) -> str:
        """Return the variable key."""
        return self._inner.key

    @property
    def kind(self) -> ItemKind:
        """Return the variable item kind."""
        return self._inner.kind

    @property
    def description(self) -> str:
        """Return the variable description."""
        return self._inner.description

    @property
    def default(self) -> str | None:
        """Return the default scalar value, if applicable."""
        return self._inner.default

    @property
    def bounds(
        self,
    ) -> (
        tuple[_IntegerBound | None, _IntegerBound | None]
        | tuple[_NumberBound | None, _NumberBound | None]
        | None
    ):
        """Return numeric min/max bounds, if applicable."""
        return self._inner.bounds

    @property
    def unit_id(self) -> str | None:
        """Return the unit identifier, if applicable."""
        return self._inner.unit_id

    @property
    def boolean_labels(self) -> tuple[str, str] | None:
        """Return (true, false) labels for boolean definitions, or None."""
        return self._inner.boolean_labels

    @property
    def choices(self) -> list[tuple[str, str]] | None:
        """Return (value, label) pairs for choice definitions, or None."""
        return self._inner.choices

    @property
    def is_input(self) -> bool | None:
        """Return whether a file or folder definition is an input, or None."""
        return self._inner.is_input

    @property
    def extension_filter(self) -> str | None:
        """Return the file extension filter, if applicable."""
        return self._inner.extension_filter

    @property
    def fields(self) -> list[ParameterDefinition] | None:
        """Return nested field definitions for map definitions, or None."""
        raw = self._inner.fields
        if raw is None:
            return None
        return [ParameterDefinition._from_native(item) for item in raw]

    @property
    def default_entries(self) -> dict[str, list[_MapDefault]] | None:
        """Return default map entries, if applicable."""
        return self._inner.default_entries

    @property
    def columns(self) -> list[ParameterDefinition] | None:
        """Return column definitions for table definitions, or None."""
        raw = self._inner.columns
        if raw is None:
            return None
        return [ParameterDefinition._from_native(item) for item in raw]

    @property
    def requirements(self) -> dict[str, ColumnRequirement] | None:
        """Return column monotonicity requirements for table definitions, or None."""
        return self._inner.requirements

    @property
    def default_rows(self) -> list[list[str]] | None:
        """Return default table rows, if applicable."""
        return self._inner.default_rows

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, VariableDefinition):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
