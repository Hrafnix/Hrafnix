"""Typed component instance and connection interfaces over the native bindings."""

from __future__ import annotations

from collections.abc import Sequence
from typing import NoReturn, final

from . import _internal
from ._constraint import Constraint
from ._copying import DetachedCopy
from ._datastore import ParameterValues
from ._definitions import VariableDefinition
from ._interface import Port
from ._types import Rotation, SourceKind
from ._unwrap import unwrap

__all__ = ["ComponentInstance", "Connection"]


@final
class ComponentInstance(DetachedCopy):
    """An editable detached component instance. Submit edits via update_component()."""

    __slots__ = ("_inner",)
    _inner: _internal.ComponentInstance

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Obtain ComponentInstance through Model or Component")

    @staticmethod
    def _from_native(inner: _internal.ComponentInstance) -> ComponentInstance:
        instance = object.__new__(ComponentInstance)
        instance._inner = inner
        return instance

    @property
    def id(self) -> str:
        """Return the instance identifier within the document."""
        return self._inner.id

    @property
    def source_kind(self) -> SourceKind:
        """Return the component source kind."""
        return self._inner.source_kind

    @property
    def plugin(self) -> str | None:
        """Return the built-in plugin key, if source_kind == 'builtin'."""
        return self._inner.plugin

    @property
    def component_key(self) -> str | None:
        """Return the built-in component key, if source_kind == 'builtin'."""
        return self._inner.component_key

    @property
    def version(self) -> int | None:
        """Return the built-in component version, if source_kind == 'builtin'."""
        return self._inner.version

    @property
    def source_path(self) -> str | None:
        """Return the relative component file path for file-backed instances."""
        return self._inner.source_path

    @property
    def name(self) -> str:
        """Return the display name of the placed component definition."""
        return self._inner.name

    @property
    def description(self) -> str:
        """Return the description of the placed component definition."""
        return self._inner.description

    @property
    def author(self) -> str:
        """Return the author of the placed component definition."""
        return self._inner.author

    @property
    def minimum_version(self) -> str:
        """Return the minimum Hrafnix version required by this instance."""
        return self._inner.minimum_version

    @property
    def position(self) -> tuple[int, int]:
        """Return the position in drawing coordinates (x, y)."""
        return self._inner.position

    @position.setter
    def position(self, value: tuple[int, int]) -> None:
        self._inner.position = value

    @property
    def rotation(self) -> Rotation:
        """Return the clockwise rotation in degrees."""
        return self._inner.rotation

    @rotation.setter
    def rotation(self, value: Rotation) -> None:
        self._inner.rotation = value

    @property
    def port_ids(self) -> list[str]:
        """Return the instance's exposed port identifiers."""
        return self._inner.port_ids

    @property
    def ports(self) -> list[Port]:
        """Return the instance's exposed ports."""
        return [Port._from_native(item) for item in self._inner.ports]

    @property
    def required_port_groups(self) -> list[list[str]]:
        """Return the instance's required-port groups."""
        return self._inner.required_port_groups

    @property
    def parameters(self) -> ParameterValues:
        """Return the editable parameter values for this instance."""
        return ParameterValues._from_native(self._inner.parameters)

    @parameters.setter
    def parameters(self, value: ParameterValues) -> None:
        self._inner.parameters = unwrap(value, ParameterValues)

    @property
    def variables(self) -> list[VariableDefinition]:
        """Return the instance's variable definitions."""
        return [VariableDefinition._from_native(item) for item in self._inner.variables]

    @property
    def constraints(self) -> list[Constraint]:
        """Return the instance's declarative constraints."""
        return [Constraint._from_native(item) for item in self._inner.constraints]

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, ComponentInstance):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class Connection(DetachedCopy):
    """An editable directed connection between two component ports."""

    __slots__ = ("_inner",)
    _inner: _internal.Connection

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Obtain Connection through Model or Component")

    @staticmethod
    def _from_native(inner: _internal.Connection) -> Connection:
        connection = object.__new__(Connection)
        connection._inner = inner
        return connection

    @property
    def source(self) -> tuple[str, str]:
        """Return the source endpoint as (component ID, port ID)."""
        return self._inner.source

    @source.setter
    def source(self, value: tuple[str, str]) -> None:
        self._inner.source = value

    @property
    def destination(self) -> tuple[str, str]:
        """Return the destination endpoint as (component ID, port ID)."""
        return self._inner.destination

    @destination.setter
    def destination(self, value: tuple[str, str]) -> None:
        self._inner.destination = value

    @property
    def midpoints(self) -> tuple[tuple[int, int], ...]:
        """Return the routing midpoints in drawing coordinates."""
        return self._inner.midpoints

    @midpoints.setter
    def midpoints(self, value: Sequence[tuple[int, int]]) -> None:
        self._inner.midpoints = value

    def append_midpoint(self, /, point: tuple[int, int]) -> None:
        """Append one routing midpoint in drawing coordinates."""
        self._inner.append_midpoint(point)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Connection):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
