"""Typed interface to native component definitions."""

from __future__ import annotations

from collections.abc import Generator, Sequence
from contextlib import contextmanager
from typing import NoReturn, final

from . import _internal, _project
from ._types import Rotation, ValidationMode

__all__ = ["Component"]


@final
class Component:
    """An open Hrafnix component definition.

    Lookups return detached, editable copies. Submit edited copies with the
    matching ``update_*`` method, or use an ``edit_*`` block, which commits on
    clean exit and raises ``HrafnixError`` if a conflicting change was committed
    after the block began.
    """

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

    def update_constraints(
        self, /, constraints: Sequence[_internal.Constraint]
    ) -> None:
        """Replace the component's declarative constraints."""
        self._inner.update_constraints(constraints)

    def translations(self, /) -> _internal.Translations:
        """Return the component's editable source language and translations."""
        return self._inner.translations()

    def update_translations(self, /, translations: _internal.Translations) -> None:
        """Replace the component's source language and translations."""
        self._inner.update_translations(translations)

    def parameter_definitions(self, /) -> list[_internal.ParameterDefinition]:
        """Return a copy of the ordered list of immutable parameter definitions."""
        return self._inner.parameter_definitions()

    def variable_definitions(self, /) -> list[_internal.VariableDefinition]:
        """Return the component's ordered variable definitions."""
        return self._inner.variable_definitions()

    def describe(self, /) -> dict[str, object]:
        """Describe the component, including nested definition schemas and instance GUI metadata.

        Each instance includes parameter_definitions alongside its parameter values.
        The result is JSON-compatible; inapplicable definition properties are None.
        """
        return self._inner.describe()

    def update_parameter_definitions(
        self, /, definitions: Sequence[_internal.ParameterDefinition]
    ) -> None:
        """Replace parameter definitions after checking that their keys are valid and unique."""
        self._inner.update_parameter_definitions(definitions)

    def foreground_decorations(self, /) -> list[_internal.ForegroundDecoration]:
        """Return editable snapshots of all foreground decorations in the component."""
        return self._inner.foreground_decorations()

    def foreground_decoration(
        self, /, decoration_id: str
    ) -> _internal.ForegroundDecoration:
        """Return an editable snapshot of one foreground decoration by ID."""
        return self._inner.foreground_decoration(decoration_id)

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

    def rename_foreground_decoration(self, /, decoration_id: str, new_id: str) -> None:
        """Rename a foreground decoration ID."""
        self._inner.rename_foreground_decoration(decoration_id, new_id)

    def remove_foreground_decoration(
        self, /, decoration_id: str
    ) -> _internal.ForegroundDecoration:
        """Remove and return a foreground decoration by ID."""
        return self._inner.remove_foreground_decoration(decoration_id)

    def background_decorations(self, /) -> list[_internal.BackgroundDecoration]:
        """Return editable snapshots of all background decorations in the component."""
        return self._inner.background_decorations()

    def background_decoration(
        self, /, decoration_id: str
    ) -> _internal.BackgroundDecoration:
        """Return an editable snapshot of one background decoration by ID."""
        return self._inner.background_decoration(decoration_id)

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

    def rename_background_decoration(self, /, decoration_id: str, new_id: str) -> None:
        """Rename a background decoration ID."""
        self._inner.rename_background_decoration(decoration_id, new_id)

    def remove_background_decoration(
        self, /, decoration_id: str
    ) -> _internal.BackgroundDecoration:
        """Remove and return a background decoration by ID."""
        return self._inner.remove_background_decoration(decoration_id)

    def gui_metadata(self, /) -> _internal.GuiMetadata:
        """Return the component's editable drawing dimensions and icon reference."""
        return self._inner.gui_metadata()

    def update_gui_metadata(self, /, metadata: _internal.GuiMetadata) -> None:
        """Replace the component's drawing dimensions and icon reference."""
        self._inner.update_gui_metadata(metadata)

    def ports(self, /) -> list[_internal.Port]:
        """Return editable port snapshots with requiredness derived from the wiring."""
        return self._inner.ports()

    def port(self, /, port_id: str) -> _internal.Port:
        """Return one editable port with requiredness derived from the wiring."""
        return self._inner.port(port_id)

    def add_port(self, /, port: _internal.Port) -> _internal.Port:
        """Add and return a new unbound port, with ``required`` set to false."""
        return self._inner.add_port(port)

    def update_port(self, /, port: _internal.Port) -> None:
        """Submit an edited exposed port back to the component definition."""
        self._inner.update_port(port)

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
        """Return editable snapshots of all interface components in the component."""
        return self._inner.interface_components()

    def interface_component(self, /, instance_id: str) -> _internal.InterfaceComponent:
        """Return an editable snapshot of one interface component by ID."""
        return self._inner.interface_component(instance_id)

    def add_interface_component(
        self, /, interface: _internal.InterfaceComponent
    ) -> _internal.InterfaceComponent:
        """Add an internal interface component bound to an exposed port and return it."""
        return self._inner.add_interface_component(interface)

    def update_interface_component(
        self, /, interface: _internal.InterfaceComponent
    ) -> None:
        """Submit an edited interface component back to the component definition."""
        self._inner.update_interface_component(interface)

    def rename_interface_component(self, /, instance_id: str, new_id: str) -> None:
        """Rename an interface component and rewrite its connected endpoints."""
        self._inner.rename_interface_component(instance_id, new_id)

    def remove_interface_component(
        self, /, instance_id: str
    ) -> _internal.InterfaceComponent:
        """Remove and return an interface component and its connections."""
        return self._inner.remove_interface_component(instance_id)

    def components(self, /) -> list[_internal.ComponentInstance]:
        """Return editable snapshots of all nested component instances."""
        return self._inner.components()

    def component(self, /, instance_id: str) -> _internal.ComponentInstance:
        """Return a detached copy of one nested component instance by ID.

        Submit edits with ``update_component()`` or use ``edit_component()``.
        """
        return self._inner.component(instance_id)

    def add_builtin_component(
        self,
        /,
        instance_id: str,
        plugin: str,
        component_key: str,
        position: tuple[int, int],
        *,
        version: int | None = None,
        rotation: Rotation = 0,
    ) -> _internal.ComponentInstance:
        """Place a registered built-in component and return a detached copy of it.

        When ``version`` is omitted, the latest registered version is used.
        """
        return self._inner.add_builtin_component(
            instance_id,
            plugin,
            component_key,
            position,
            version=version,
            rotation=rotation,
        )

    def add_component(
        self,
        /,
        instance_id: str,
        component: Component,
        position: tuple[int, int],
        *,
        rotation: Rotation = 0,
    ) -> _internal.ComponentInstance:
        """Place an instance of a component definition from this project and return it."""
        return self._inner.add_component(
            instance_id,
            component._inner,
            position,
            rotation=rotation,
        )

    def update_component(self, /, component: _internal.ComponentInstance) -> None:
        """Replace the nested instance matching the copy\'s ID, including its parameters."""
        self._inner.update_component(component)

    def update_component_parameters(
        self, /, instance_id: str, parameters: _internal.ParameterValues
    ) -> None:
        """Merge parameter values into a nested instance, leaving its other fields unchanged."""
        self._inner.update_component_parameters(instance_id, parameters)

    def rename_component(self, /, instance_id: str, new_id: str) -> None:
        """Rename an existing nested component instance and rewrite its connections."""
        self._inner.rename_component(instance_id, new_id)

    def remove_component(self, /, instance_id: str) -> _internal.ComponentInstance:
        """Remove and return a nested component instance and its connections."""
        return self._inner.remove_component(instance_id)

    def refresh_component(self, /, instance_id: str) -> list[_internal.Connection]:
        """Refresh a nested instance from its source definition; return removed wires."""
        return self._inner.refresh_component(instance_id)

    def connections(self, /) -> list[_internal.Connection]:
        """Return editable snapshots of all internal connections in the component."""
        return self._inner.connections()

    def connection(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> _internal.Connection:
        """Return a detached copy of the connection with the directed endpoints.

        Submit edits with ``update_connection()`` or use ``edit_connection()``.
        """
        return self._inner.connection(source, destination)

    def connect(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> _internal.Connection:
        """Connect two ports specified as (component ID, port ID) pairs and return it."""
        return self._inner.connect(source, destination)

    def update_connection(self, /, connection: _internal.Connection) -> None:
        """Submit an edited connection (endpoints and/or midpoints) back to the component."""
        self._inner.update_connection(connection)

    def disconnect(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> _internal.Connection:
        """Remove and return the connection matching the directed endpoints."""
        return self._inner.disconnect(source, destination)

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

    def validate(self, /, mode: ValidationMode = "full") -> list[_internal.Diagnostic]:
        """Return diagnostics without changing the component.

        ``"save"`` checks what ``save()`` enforces. ``"structure"`` also requires
        required ports to be connected. ``"expression"`` only evaluates
        expressions. ``"full"`` runs both structure and expression checks.
        """
        return self._inner.validate(mode)

    def check_component_sources(self, /) -> None:
        """Raise ``HrafnixError`` if any placed instance's source is stale or missing.

        Reads local definitions from disk and checks only immediate instances;
        use ``refresh_component()`` to update a stale instance.
        """
        self._inner.check_component_sources()

    @contextmanager
    def edit_component(
        self, /, instance_id: str
    ) -> Generator[_internal.ComponentInstance, None, None]:
        """Yield an editable component instance and submit it when the block exits cleanly."""
        component = self._inner.component(instance_id)
        baseline = _internal._copy_edit_value(component)
        yield component
        self._inner._commit_edit(baseline, component)

    @contextmanager
    def edit_connection(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> Generator[_internal.Connection, None, None]:
        """Edit a connection; assign ``midpoints`` or use ``append_midpoint()``."""
        connection = self._inner.connection(source, destination)
        baseline = _internal._copy_edit_value(connection)
        yield connection
        self._inner._commit_edit(baseline, connection)

    @contextmanager
    def edit_constraints(self, /) -> Generator[list[_internal.Constraint], None, None]:
        """Yield the editable constraint list and submit it when the block exits cleanly."""
        constraints = self._inner.constraints()
        baseline = _internal._copy_edit_value(constraints)
        yield constraints
        self._inner._commit_edit(baseline, constraints)

    @contextmanager
    def edit_translations(self, /) -> Generator[_internal.Translations, None, None]:
        """Edit translations with ``set_entry()``, ``remove_entry()``, or assignment."""
        translations = self._inner.translations()
        baseline = _internal._copy_edit_value(translations)
        yield translations
        self._inner._commit_edit(baseline, translations)

    @contextmanager
    def edit_foreground_decoration(
        self, /, decoration_id: str
    ) -> Generator[_internal.ForegroundDecoration, None, None]:
        """Yield an editable foreground decoration and submit it when the block exits cleanly."""
        decoration = self._inner.foreground_decoration(decoration_id)
        baseline = _internal._copy_edit_value(decoration)
        yield decoration
        self._inner._commit_edit(baseline, decoration)

    @contextmanager
    def edit_background_decoration(
        self, /, decoration_id: str
    ) -> Generator[_internal.BackgroundDecoration, None, None]:
        """Yield an editable background decoration and submit it when the block exits cleanly."""
        decoration = self._inner.background_decoration(decoration_id)
        baseline = _internal._copy_edit_value(decoration)
        yield decoration
        self._inner._commit_edit(baseline, decoration)

    @contextmanager
    def edit_gui_metadata(self, /) -> Generator[_internal.GuiMetadata, None, None]:
        """Yield editable GUI metadata and submit it when the block exits cleanly."""
        metadata = self._inner.gui_metadata()
        baseline = _internal._copy_edit_value(metadata)
        yield metadata
        self._inner._commit_edit(baseline, metadata)

    @contextmanager
    def edit_port(self, /, port_id: str) -> Generator[_internal.Port, None, None]:
        """Yield an editable port and submit it when the block exits cleanly."""
        port = self._inner.port(port_id)
        baseline = _internal._copy_edit_value(port)
        yield port
        self._inner._commit_edit(baseline, port)

    @contextmanager
    def edit_interface_component(
        self, /, instance_id: str
    ) -> Generator[_internal.InterfaceComponent, None, None]:
        """Yield an editable interface component and submit it when the block exits cleanly."""
        interface = self._inner.interface_component(instance_id)
        baseline = _internal._copy_edit_value(interface)
        yield interface
        self._inner._commit_edit(baseline, interface)

    def __repr__(self) -> str:
        return repr(self._inner)
