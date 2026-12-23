"""Typed interface to native component definitions."""

from __future__ import annotations

from typing import Literal, NoReturn, Optional, final

from . import _internal, _project

_ValidationMode = Literal["save", "structure", "expression", "full"]
_Rotation = Literal[0, 90, 180, 270]
_PortRole = Literal[
    "input",
    "output",
    "power",
    "bidirectional-signal",
    "power-multi",
    "input-multi",
    "petri-net",
    "petri-net-multi",
]

__all__ = ["Component"]


@final
class Component:
    """An open Hrafnix component definition."""

    __slots__ = ("_inner",)
    _inner: _internal.Component

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Open a Component through Project")

    @staticmethod
    def _from_native(inner: _internal.Component) -> Component:
        component = object.__new__(Component)
        component._inner = inner
        return component

    @property
    def file_name(self) -> str:
        """Return the local filename."""
        return self._inner.file_name

    @property
    def file_path(self) -> str:
        """Return the absolute path where the component is saved."""
        return self._inner.file_path

    @property
    def is_in_memory(self) -> bool:
        """Return whether the component has never been loaded or saved."""
        return self._inner.is_in_memory

    @property
    def is_dirty(self) -> bool:
        """Return whether the component is a draft or has unsaved edits."""
        return self._inner.is_dirty

    @property
    def name(self) -> str:
        """Return the display name, independent of the filename."""
        return self._inner.name

    @name.setter
    def name(self, value: str) -> None:
        self._inner.name = value

    @property
    def description(self) -> str:
        """Return the component's description."""
        return self._inner.description

    @description.setter
    def description(self, value: str) -> None:
        self._inner.description = value

    @property
    def author(self) -> str:
        """Return the component's author."""
        return self._inner.author

    @author.setter
    def author(self, value: str) -> None:
        self._inner.author = value

    @property
    def minimum_version(self) -> str:
        """Return the minimum Hrafnix version recorded in the metadata."""
        return self._inner.minimum_version

    def constraints(self, /) -> list[_internal.Constraint]:
        """Return the component's declarative constraints."""
        return self._inner.constraints()

    def update_constraints(self, /, constraints: list[_internal.Constraint]) -> None:
        """Replace the component's declarative constraints."""
        self._inner.update_constraints(constraints)

    def translations(self, /) -> _internal.Translations:
        """Return the component's editable source language and translations."""
        return self._inner.translations()

    def update_translations(self, /, translations: _internal.Translations) -> None:
        """Replace the component's source language and translations."""
        self._inner.update_translations(translations)

    def foreground_decorations(self, /) -> list[_internal.ForegroundDecoration]:
        """Return editable snapshots of all foreground decorations in the component."""
        return self._inner.foreground_decorations()

    def foreground_decoration(self, /, id: str) -> _internal.ForegroundDecoration:
        """Return an editable snapshot of one foreground decoration by ID."""
        return self._inner.foreground_decoration(id)

    def add_foreground_decoration(
        self, /, decoration: _internal.ForegroundDecoration
    ) -> _internal.ForegroundDecoration:
        """Add a foreground decoration to the component and return it."""
        return self._inner.add_foreground_decoration(decoration)

    def update_foreground_decoration(
        self, /, decoration: _internal.ForegroundDecoration
    ) -> None:
        """Update an existing foreground decoration matching the snapshot's ID."""
        self._inner.update_foreground_decoration(decoration)

    def rename_foreground_decoration(self, /, id: str, new_id: str) -> None:
        """Rename a foreground decoration ID."""
        self._inner.rename_foreground_decoration(id, new_id)

    def remove_foreground_decoration(
        self, /, id: str
    ) -> _internal.ForegroundDecoration:
        """Remove and return a foreground decoration by ID."""
        return self._inner.remove_foreground_decoration(id)

    def background_decorations(self, /) -> list[_internal.BackgroundDecoration]:
        """Return editable snapshots of all background decorations in the component."""
        return self._inner.background_decorations()

    def background_decoration(self, /, id: str) -> _internal.BackgroundDecoration:
        """Return an editable snapshot of one background decoration by ID."""
        return self._inner.background_decoration(id)

    def add_background_decoration(
        self, /, decoration: _internal.BackgroundDecoration
    ) -> _internal.BackgroundDecoration:
        """Add a background decoration to the component and return it."""
        return self._inner.add_background_decoration(decoration)

    def update_background_decoration(
        self, /, decoration: _internal.BackgroundDecoration
    ) -> None:
        """Update an existing background decoration matching the snapshot's ID."""
        self._inner.update_background_decoration(decoration)

    def rename_background_decoration(self, /, id: str, new_id: str) -> None:
        """Rename a background decoration ID."""
        self._inner.rename_background_decoration(id, new_id)

    def remove_background_decoration(
        self, /, id: str
    ) -> _internal.BackgroundDecoration:
        """Remove and return a background decoration by ID."""
        return self._inner.remove_background_decoration(id)

    def gui_metadata(self, /) -> _internal.GuiMetadata:
        """Return the component's drawing dimensions and icon reference."""
        return self._inner.gui_metadata()

    def set_gui_metadata(self, /, width: int, height: int, icon: str) -> None:
        """Replace the component's drawing dimensions and icon file reference."""
        self._inner.set_gui_metadata(width, height, icon)

    def ports(self, /) -> list[_internal.Port]:
        """Return exposed port snapshots with requiredness derived from the wiring."""
        return self._inner.ports()

    def port(self, /, port_id: str) -> _internal.Port:
        """Return one exposed port with requiredness derived from the wiring."""
        return self._inner.port(port_id)

    def add_port(
        self,
        /,
        port_id: str,
        display_name: str,
        role: _PortRole,
        *,
        domain: Optional[str] = None,
        location: tuple[int, int] = (0, 0),
    ) -> None:
        """Add an exposed port to the component definition."""
        self._inner.add_port(
            port_id,
            display_name,
            role,
            domain=domain,
            location=location,
        )

    def update_port(
        self,
        /,
        port_id: str,
        *,
        display_name: Optional[str] = None,
        role: Optional[_PortRole] = None,
        domain: Optional[str] = None,
        location: Optional[tuple[int, int]] = None,
    ) -> None:
        """Update fields on an existing exposed port."""
        self._inner.update_port(
            port_id,
            display_name=display_name,
            role=role,
            domain=domain,
            location=location,
        )

    def rename_port(self, /, port_id: str, new_id: str) -> None:
        """Rename an exposed port and rewrite matching bindings and wires."""
        self._inner.rename_port(port_id, new_id)

    def remove_port(self, /, port_id: str) -> _internal.Port:
        """Remove and return an exposed port and any interface node bound to it."""
        return self._inner.remove_port(port_id)

    def required_port_groups(self, /) -> list[list[str]]:
        """Return the derived required-port groups for this component."""
        return self._inner.required_port_groups()

    def interface_components(self, /) -> list[_internal.InterfaceComponent]:
        """Return snapshots of all interface components in the component."""
        return self._inner.interface_components()

    def interface_component(self, /, instance_id: str) -> _internal.InterfaceComponent:
        """Return a snapshot of one interface component by ID."""
        return self._inner.interface_component(instance_id)

    def add_interface_component(
        self,
        /,
        instance_id: str,
        port_id: str,
        position: tuple[int, int],
        *,
        rotation: _Rotation = 0,
    ) -> None:
        """Add an internal interface component bound to an exposed port."""
        self._inner.add_interface_component(
            instance_id, port_id, position, rotation=rotation
        )

    def update_interface_component(
        self,
        /,
        instance_id: str,
        *,
        port_id: Optional[str] = None,
        position: Optional[tuple[int, int]] = None,
        rotation: Optional[_Rotation] = None,
    ) -> None:
        """Update an interface component's bound port, position, or rotation."""
        self._inner.update_interface_component(
            instance_id, port_id=port_id, position=position, rotation=rotation
        )

    def rename_interface_component(self, /, instance_id: str, new_id: str) -> None:
        """Rename an interface component and rewrite its connected endpoints."""
        self._inner.rename_interface_component(instance_id, new_id)

    def remove_interface_component(
        self, /, instance_id: str
    ) -> _internal.InterfaceComponent:
        """Remove and return an interface component and its connections."""
        return self._inner.remove_interface_component(instance_id)

    def components(self, /) -> list[_internal.ComponentInstance]:
        """Return snapshots of all nested component instances."""
        return self._inner.components()

    def component(self, /, instance_id: str) -> _internal.ComponentInstance:
        """Return a snapshot of one nested component instance by ID."""
        return self._inner.component(instance_id)

    def add_builtin_component(
        self,
        /,
        instance_id: str,
        plugin: str,
        component_key: str,
        version: int,
        position: tuple[int, int],
        *,
        rotation: _Rotation = 0,
        parameters: Optional[dict[str, str]] = None,
    ) -> None:
        """Place a registered built-in with optional rotation and numeric overrides."""
        self._inner.add_builtin_component(
            instance_id,
            plugin,
            component_key,
            version,
            position,
            rotation=rotation,
            parameters=parameters,
        )

    def add_component(
        self,
        /,
        instance_id: str,
        component: Component,
        position: tuple[int, int],
        *,
        rotation: _Rotation = 0,
        parameters: Optional[dict[str, str]] = None,
    ) -> None:
        """Place an instance of a component definition from this project."""
        self._inner.add_component(
            instance_id,
            component._inner,
            position,
            rotation=rotation,
            parameters=parameters,
        )

    def move_component(self, /, instance_id: str, position: tuple[int, int]) -> None:
        """Move an existing nested component instance to a new drawing position."""
        self._inner.move_component(instance_id, position)

    def rotate_component(self, /, instance_id: str, rotation: _Rotation) -> None:
        """Rotate an existing nested component instance to 0, 90, 180, or 270 degrees."""
        self._inner.rotate_component(instance_id, rotation)

    def rename_component(self, /, instance_id: str, new_id: str) -> None:
        """Rename an existing nested component instance and rewrite its connections."""
        self._inner.rename_component(instance_id, new_id)

    def remove_component(self, /, instance_id: str) -> _internal.ComponentInstance:
        """Remove and return a nested component instance and its connections."""
        return self._inner.remove_component(instance_id)

    def refresh_component(self, /, instance_id: str) -> list[_internal.Connection]:
        """Refresh a nested instance from its source definition; return removed wires."""
        return self._inner.refresh_component(instance_id)

    def set_component_parameters(
        self, /, instance_id: str, parameters: dict[str, str]
    ) -> None:
        """Update numeric parameter expressions on an existing nested instance."""
        self._inner.set_component_parameters(instance_id, parameters)

    def connections(self, /) -> list[_internal.Connection]:
        """Return snapshots of all internal connections in the component."""
        return self._inner.connections()

    def connect(self, /, source: tuple[str, str], destination: tuple[str, str]) -> None:
        """Connect two ports specified as (component ID, port ID) pairs."""
        self._inner.connect(source, destination)

    def disconnect(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> _internal.Connection:
        """Remove and return the connection matching the directed endpoints."""
        return self._inner.disconnect(source, destination)

    def set_connection_endpoints(
        self,
        /,
        source: tuple[str, str],
        destination: tuple[str, str],
        new_source: tuple[str, str],
        new_destination: tuple[str, str],
    ) -> None:
        """Reconnect an existing connection to new endpoints."""
        self._inner.set_connection_endpoints(
            source, destination, new_source, new_destination
        )

    def set_connection_midpoints(
        self,
        /,
        source: tuple[str, str],
        destination: tuple[str, str],
        midpoints: list[tuple[int, int]],
    ) -> None:
        """Update the drawing midpoints on an existing connection."""
        self._inner.set_connection_midpoints(source, destination, midpoints)

    def save(self, /) -> None:
        """Save the component to its current path."""
        self._inner.save()

    def save_as(self, /, file_name: str) -> None:
        """Save to another local filename and adopt it on success."""
        self._inner.save_as(file_name)

    def reload(self, /) -> None:
        """Reload the component from disk, replacing unsaved changes on success."""
        self._inner.reload()

    def revert_to_last_save(self, /) -> None:
        """Discard changes since the last load or save without reading disk."""
        self._inner.revert_to_last_save()

    def snapshot(self, /) -> _internal.ComponentSnapshot:
        """Capture an immutable point-in-time snapshot of this component."""
        return self._inner.snapshot()

    def restore_snapshot(self, /, snapshot: _internal.ComponentSnapshot) -> None:
        """Restore editable state from a previously captured ComponentSnapshot."""
        self._inner.restore_snapshot(snapshot)

    def fork(self, /) -> Component:
        """Create an independent in-memory copy of this component in the same project."""
        return Component._from_native(self._inner.fork())

    def copy_to_project(
        self, /, project: _project.Project, file_name: str
    ) -> Component:
        """Copy this component into another project as an unsaved draft."""
        return Component._from_native(
            self._inner.copy_to_project(project._inner, file_name)
        )

    def validate(self, /, mode: _ValidationMode = "full") -> list[_internal.Diagnostic]:
        """Return diagnostics for the requested mode without changing the component."""
        return self._inner.validate(mode)

    def check_component_sources(self, /) -> None:
        """Check immediate component source references against their definitions."""
        self._inner.check_component_sources()
