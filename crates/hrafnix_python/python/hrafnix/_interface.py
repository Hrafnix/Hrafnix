"""Typed component interface objects over the native bindings."""

from __future__ import annotations

from typing import final

from . import _internal
from ._copying import DetachedCopy
from ._types import PortRole, Rotation

__all__ = ["GuiMetadata", "InterfaceComponent", "Port"]


@final
class Port(DetachedCopy):
    """An exposed port on a component definition or placed instance."""

    __slots__ = ("_inner",)
    _inner: _internal.Port

    def __init__(
        self,
        id: str,
        display_name: str,
        role: PortRole,
        *,
        domain: str | None = None,
        location: tuple[int, int] = (0, 0),
    ) -> None:
        self._inner = _internal.Port(
            id,
            display_name,
            role,
            domain=domain,
            location=location,
        )

    @staticmethod
    def _from_native(inner: _internal.Port) -> Port:
        port = object.__new__(Port)
        port._inner = inner
        return port

    @property
    def id(self) -> str:
        """Return the port identifier."""
        return self._inner.id

    @property
    def display_name(self) -> str:
        """Return the port's human-readable label."""
        return self._inner.display_name

    @display_name.setter
    def display_name(self, value: str) -> None:
        self._inner.display_name = value

    @property
    def role(self) -> PortRole:
        """Return the port role."""
        return self._inner.role

    @role.setter
    def role(self, value: PortRole) -> None:
        self._inner.role = value

    @property
    def domain(self) -> str | None:
        """Return the port domain, if applicable to its role."""
        return self._inner.domain

    @domain.setter
    def domain(self, value: str | None) -> None:
        self._inner.domain = value

    @property
    def location(self) -> tuple[int, int]:
        """Return the port location on the component icon."""
        return self._inner.location

    @location.setter
    def location(self, value: tuple[int, int]) -> None:
        self._inner.location = value

    @property
    def required(self) -> bool:
        """Return whether the port is required to be connected."""
        return self._inner.required

    def set_type(self, /, role: PortRole, domain: str | None = None) -> None:
        """Update the port role and optional domain atomically."""
        self._inner.set_type(role, domain)

    @staticmethod
    def domains(role: PortRole) -> list[str]:
        """Return the valid domain names for a given port role."""
        return _internal.Port.domains(role)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Port):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class InterfaceComponent(DetachedCopy):
    """An internal interface node bound to an exposed component port."""

    __slots__ = ("_inner",)
    _inner: _internal.InterfaceComponent

    def __init__(
        self,
        id: str,
        port: str,
        position: tuple[int, int],
        *,
        rotation: Rotation = 0,
    ) -> None:
        self._inner = _internal.InterfaceComponent(
            id,
            port,
            position,
            rotation=rotation,
        )

    @staticmethod
    def _from_native(inner: _internal.InterfaceComponent) -> InterfaceComponent:
        interface = object.__new__(InterfaceComponent)
        interface._inner = inner
        return interface

    @property
    def id(self) -> str:
        """Return the interface component identifier."""
        return self._inner.id

    @property
    def port(self) -> str:
        """Return the exposed port ID bound to this interface component."""
        return self._inner.port

    @port.setter
    def port(self, value: str) -> None:
        self._inner.port = value

    @property
    def position(self) -> tuple[int, int]:
        """Return the position in drawing coordinates."""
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

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, InterfaceComponent):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class GuiMetadata(DetachedCopy):
    """Drawing dimensions and optional icon reference for a component."""

    __slots__ = ("_inner",)
    _inner: _internal.GuiMetadata

    def __init__(self, width: int, height: int, icon: str | None = None) -> None:
        self._inner = _internal.GuiMetadata(width, height, icon)

    @staticmethod
    def _from_native(inner: _internal.GuiMetadata) -> GuiMetadata:
        metadata = object.__new__(GuiMetadata)
        metadata._inner = inner
        return metadata

    @property
    def width(self) -> int:
        """Return the component drawing width."""
        return self._inner.width

    @width.setter
    def width(self, value: int) -> None:
        self._inner.width = value

    @property
    def height(self) -> int:
        """Return the component drawing height."""
        return self._inner.height

    @height.setter
    def height(self, value: int) -> None:
        self._inner.height = value

    @property
    def icon(self) -> str | None:
        """Return the optional icon path or reference."""
        return self._inner.icon

    @icon.setter
    def icon(self, value: str | None) -> None:
        self._inner.icon = value

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, GuiMetadata):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
