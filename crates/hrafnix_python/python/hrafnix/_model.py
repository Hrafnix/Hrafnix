"""Typed interface to native models."""

from __future__ import annotations

from collections.abc import Generator, Sequence
from contextlib import contextmanager
from typing import NoReturn, final

from . import _component, _internal, _project
from ._constraint import Constraint
from ._copying import ImmutableCopy, NotCopyable
from ._datastore import GlobalSettings, ParameterValues
from ._decoration import BackgroundDecoration, ForegroundDecoration
from ._definitions import ParameterDefinition, VariableDefinition
from ._diagnostics import Diagnostic
from ._instance import ComponentInstance, Connection
from ._translations import Translations
from ._types import Rotation, ValidationMode
from ._unwrap import unwrap, unwrap_sequence

__all__ = ["Model", "ModelSnapshot"]


@final
class ModelSnapshot(ImmutableCopy):
    """An immutable point-in-time snapshot of a Hrafnix model."""

    __slots__ = ("_inner",)
    _inner: _internal.ModelSnapshot

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Capture a ModelSnapshot through Model.snapshot()")

    @staticmethod
    def _from_native(inner: _internal.ModelSnapshot) -> ModelSnapshot:
        snapshot = object.__new__(ModelSnapshot)
        snapshot._inner = inner
        return snapshot

    @property
    def name(self) -> str:
        """Return the snapshotted display name."""
        return self._inner.name

    @property
    def description(self) -> str:
        """Return the snapshotted description."""
        return self._inner.description

    @property
    def author(self) -> str:
        """Return the snapshotted author."""
        return self._inner.author

    @property
    def minimum_version(self) -> str:
        """Return the snapshotted minimum Hrafnix version."""
        return self._inner.minimum_version

    def components(self, /) -> list[ComponentInstance]:
        """Return editable copies of the snapshotted component instances."""
        return [
            ComponentInstance._from_native(item) for item in self._inner.components()
        ]

    def connections(self, /) -> list[Connection]:
        """Return editable copies of the snapshotted connections."""
        return [Connection._from_native(item) for item in self._inner.connections()]

    def global_settings(self, /) -> GlobalSettings:
        """Return an editable copy of the snapshotted global settings."""
        return GlobalSettings._from_native(self._inner.global_settings())

    def parameter_definitions(self, /) -> list[ParameterDefinition]:
        """Return the snapshotted parameter definitions."""
        return [
            ParameterDefinition._from_native(item)
            for item in self._inner.parameter_definitions()
        ]

    def variable_definitions(self, /) -> list[VariableDefinition]:
        """Return the snapshotted variable definitions."""
        return [
            VariableDefinition._from_native(item)
            for item in self._inner.variable_definitions()
        ]

    def constraints(self, /) -> list[Constraint]:
        """Return the snapshotted declarative constraints."""
        return [Constraint._from_native(item) for item in self._inner.constraints()]

    def describe(self, /) -> dict[str, object]:
        """Describe the snapshotted model as a JSON-compatible dictionary."""
        return self._inner.describe()

    def translations(self, /) -> Translations:
        """Return an editable copy of the snapshotted translations."""
        return Translations._from_native(self._inner.translations())

    def foreground_decorations(self, /) -> list[ForegroundDecoration]:
        """Return editable copies of the snapshotted foreground decorations."""
        return [
            ForegroundDecoration._from_native(item)
            for item in self._inner.foreground_decorations()
        ]

    def background_decorations(self, /) -> list[BackgroundDecoration]:
        """Return editable copies of the snapshotted background decorations."""
        return [
            BackgroundDecoration._from_native(item)
            for item in self._inner.background_decorations()
        ]

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, ModelSnapshot):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class Model(NotCopyable):
    """An open Hrafnix model.

    Lookups return detached, editable copies. Submit edited copies with the
    matching ``update_*`` method, or use an ``edit_*`` block, which commits on
    clean exit and raises ``HrafnixError`` if a conflicting change was committed
    after the block began.
    """

    __slots__ = ("_inner",)
    _copy_error = "Model is a shared document handle and cannot be copied"
    _inner: _internal.Model

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Open a Model through Project")

    @staticmethod
    def _from_native(inner: _internal.Model) -> Model:
        model = object.__new__(Model)
        model._inner = inner
        return model

    @property
    def file_name(self) -> str:
        """Return the local filename."""
        return self._inner.file_name

    @property
    def file_path(self) -> str:
        """Return the absolute path where the document is saved."""
        return self._inner.file_path

    @property
    def is_in_memory(self) -> bool:
        """Return whether the document has never been loaded or saved."""
        return self._inner.is_in_memory

    @property
    def is_dirty(self) -> bool:
        """Return whether the document is a draft or has unsaved edits."""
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
        """Return the document's description."""
        return self._inner.description

    @description.setter
    def description(self, value: str) -> None:
        self._inner.description = value

    @property
    def author(self) -> str:
        """Return the document's author."""
        return self._inner.author

    @author.setter
    def author(self, value: str) -> None:
        self._inner.author = value

    @property
    def minimum_version(self) -> str:
        """Return the minimum Hrafnix version recorded in the metadata."""
        return self._inner.minimum_version

    def global_settings(self, /) -> GlobalSettings:
        """Return the model's editable global settings."""
        return GlobalSettings._from_native(self._inner.global_settings())

    def update_global_settings(self, /, settings: GlobalSettings) -> None:
        """Merge edited global settings back into the model."""
        self._inner.update_global_settings(unwrap(settings, GlobalSettings))

    def parameter_definitions(self, /) -> list[ParameterDefinition]:
        """Return the model's ordered parameter definitions."""
        return [
            ParameterDefinition._from_native(item)
            for item in self._inner.parameter_definitions()
        ]

    def variable_definitions(self, /) -> list[VariableDefinition]:
        """Return the model's ordered variable definitions."""
        return [
            VariableDefinition._from_native(item)
            for item in self._inner.variable_definitions()
        ]

    def describe(self, /) -> dict[str, object]:
        """Describe the model, including nested definition schemas and instance GUI metadata.

        Each instance includes parameter_definitions alongside its parameter values.
        The result is JSON-compatible; inapplicable definition properties are None.
        """
        return self._inner.describe()

    def constraints(self, /) -> list[Constraint]:
        """Return the model's declarative constraints."""
        return [Constraint._from_native(item) for item in self._inner.constraints()]

    def update_constraints(self, /, constraints: Sequence[Constraint]) -> None:
        """Replace the model's declarative constraints."""
        self._inner.update_constraints(unwrap_sequence(constraints, Constraint))

    def translations(self, /) -> Translations:
        """Return the model's editable source language and translations."""
        return Translations._from_native(self._inner.translations())

    def update_translations(self, /, translations: Translations) -> None:
        """Replace the model's source language and translations."""
        self._inner.update_translations(unwrap(translations, Translations))

    def foreground_decorations(self, /) -> list[ForegroundDecoration]:
        """Return editable snapshots of all foreground decorations in the model."""
        return [
            ForegroundDecoration._from_native(item)
            for item in self._inner.foreground_decorations()
        ]

    def foreground_decoration(self, /, decoration_id: str) -> ForegroundDecoration:
        """Return an editable snapshot of one foreground decoration by ID."""
        return ForegroundDecoration._from_native(
            self._inner.foreground_decoration(decoration_id)
        )

    def add_foreground_decoration(
        self, /, decoration: ForegroundDecoration
    ) -> ForegroundDecoration:
        """Add a foreground decoration to the model and return it."""
        return ForegroundDecoration._from_native(
            self._inner.add_foreground_decoration(
                unwrap(decoration, ForegroundDecoration)
            )
        )

    def update_foreground_decoration(self, /, decoration: ForegroundDecoration) -> None:
        """Update an existing foreground decoration matching the snapshot's ID."""
        self._inner.update_foreground_decoration(
            unwrap(decoration, ForegroundDecoration)
        )

    def rename_foreground_decoration(self, /, decoration_id: str, new_id: str) -> None:
        """Rename a foreground decoration ID."""
        self._inner.rename_foreground_decoration(decoration_id, new_id)

    def remove_foreground_decoration(
        self, /, decoration_id: str
    ) -> ForegroundDecoration:
        """Remove and return a foreground decoration by ID."""
        return ForegroundDecoration._from_native(
            self._inner.remove_foreground_decoration(decoration_id)
        )

    def background_decorations(self, /) -> list[BackgroundDecoration]:
        """Return editable snapshots of all background decorations in the model."""
        return [
            BackgroundDecoration._from_native(item)
            for item in self._inner.background_decorations()
        ]

    def background_decoration(self, /, decoration_id: str) -> BackgroundDecoration:
        """Return an editable snapshot of one background decoration by ID."""
        return BackgroundDecoration._from_native(
            self._inner.background_decoration(decoration_id)
        )

    def add_background_decoration(
        self, /, decoration: BackgroundDecoration
    ) -> BackgroundDecoration:
        """Add a background decoration to the model and return it."""
        return BackgroundDecoration._from_native(
            self._inner.add_background_decoration(
                unwrap(decoration, BackgroundDecoration)
            )
        )

    def update_background_decoration(self, /, decoration: BackgroundDecoration) -> None:
        """Update an existing background decoration matching the snapshot's ID."""
        self._inner.update_background_decoration(
            unwrap(decoration, BackgroundDecoration)
        )

    def rename_background_decoration(self, /, decoration_id: str, new_id: str) -> None:
        """Rename a background decoration ID."""
        self._inner.rename_background_decoration(decoration_id, new_id)

    def remove_background_decoration(
        self, /, decoration_id: str
    ) -> BackgroundDecoration:
        """Remove and return a background decoration by ID."""
        return BackgroundDecoration._from_native(
            self._inner.remove_background_decoration(decoration_id)
        )

    def components(self, /) -> list[ComponentInstance]:
        """Return editable snapshots of all component instances in the model."""
        return [
            ComponentInstance._from_native(item) for item in self._inner.components()
        ]

    def component(self, /, instance_id: str) -> ComponentInstance:
        """Return a detached copy of one component instance by ID.

        Submit edits with ``update_component()`` or use ``edit_component()``.
        """
        return ComponentInstance._from_native(self._inner.component(instance_id))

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
    ) -> ComponentInstance:
        """Place a registered built-in component and return a detached copy of it.

        When ``version`` is omitted, the latest registered version is used.
        """
        return ComponentInstance._from_native(
            self._inner.add_builtin_component(
                instance_id,
                plugin,
                component_key,
                position,
                version=version,
                rotation=rotation,
            )
        )

    def add_component(
        self,
        /,
        instance_id: str,
        component: _component.Component,
        position: tuple[int, int],
        *,
        rotation: Rotation = 0,
    ) -> ComponentInstance:
        """Place an instance of a component definition from this project and return it."""
        return ComponentInstance._from_native(
            self._inner.add_component(
                instance_id,
                unwrap(component, _component.Component),
                position,
                rotation=rotation,
            )
        )

    def update_component(self, /, component: ComponentInstance) -> None:
        """Replace the instance matching the copy's ID, including its parameters."""
        self._inner.update_component(unwrap(component, ComponentInstance))

    def update_component_parameters(
        self, /, instance_id: str, parameters: ParameterValues
    ) -> None:
        """Merge parameter values into an instance, leaving its other fields unchanged."""
        self._inner.update_component_parameters(
            instance_id, unwrap(parameters, ParameterValues)
        )

    def rename_component(self, /, instance_id: str, new_id: str) -> None:
        """Rename an existing component instance and rewrite its connections."""
        self._inner.rename_component(instance_id, new_id)

    def remove_component(self, /, instance_id: str) -> ComponentInstance:
        """Remove and return a component instance and its connections."""
        return ComponentInstance._from_native(self._inner.remove_component(instance_id))

    def refresh_component(self, /, instance_id: str) -> list[Connection]:
        """Refresh an instance from its source definition; return removed wires."""
        return [
            Connection._from_native(item)
            for item in self._inner.refresh_component(instance_id)
        ]

    def connections(self, /) -> list[Connection]:
        """Return editable snapshots of all connections in the model."""
        return [Connection._from_native(item) for item in self._inner.connections()]

    def connection(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> Connection:
        """Return a detached copy of the connection with the directed endpoints.

        Submit edits with ``update_connection()`` or use ``edit_connection()``.
        """
        return Connection._from_native(self._inner.connection(source, destination))

    def connect(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> Connection:
        """Connect two ports specified as (component ID, port ID) pairs and return it."""
        return Connection._from_native(self._inner.connect(source, destination))

    def update_connection(self, /, connection: Connection) -> None:
        """Submit an edited connection (endpoints and/or midpoints) back to the model."""
        self._inner.update_connection(unwrap(connection, Connection))

    def disconnect(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> Connection:
        """Remove and return the connection matching the directed endpoints."""
        return Connection._from_native(self._inner.disconnect(source, destination))

    def save(self, /) -> None:
        """Save the document to its current path."""
        self._inner.save()

    def save_as(self, /, file_name: str) -> None:
        """Save to another local filename and adopt it on success."""
        self._inner.save_as(file_name)

    def reload(self, /) -> None:
        """Reload the document from disk, replacing unsaved changes on success."""
        self._inner.reload()

    def revert_to_last_save(self, /) -> None:
        """Discard changes since the last load or save without reading disk."""
        self._inner.revert_to_last_save()

    def snapshot(self, /) -> ModelSnapshot:
        """Capture an immutable point-in-time snapshot of this model."""
        return ModelSnapshot._from_native(self._inner.snapshot())

    def restore_snapshot(self, /, snapshot: ModelSnapshot) -> None:
        """Restore editable state from a previously captured ModelSnapshot."""
        self._inner.restore_snapshot(unwrap(snapshot, ModelSnapshot))

    def fork(self, /) -> Model:
        """Create an independent in-memory copy of this model in the same project."""
        return Model._from_native(self._inner.fork())

    def copy_to_project(self, /, project: _project.Project, file_name: str) -> Model:
        """Copy this model into another project as an unsaved draft."""
        return Model._from_native(
            self._inner.copy_to_project(unwrap(project, _project.Project), file_name)
        )

    def validate(self, /, mode: ValidationMode = "full") -> list[Diagnostic]:
        """Return diagnostics without changing the model.

        ``"save"`` checks what ``save()`` enforces. ``"structure"`` also requires
        required ports to be connected. ``"expression"`` only evaluates
        expressions. ``"full"`` runs both structure and expression checks.
        """
        return [Diagnostic._from_native(item) for item in self._inner.validate(mode)]

    def check_component_sources(self, /) -> None:
        """Raise ``HrafnixError`` if any placed instance's source is stale or missing.

        Reads local definitions from disk and checks only immediate instances;
        use ``refresh_component()`` to update a stale instance.
        """
        self._inner.check_component_sources()

    @contextmanager
    def edit_component(
        self, /, instance_id: str
    ) -> Generator[ComponentInstance, None, None]:
        """Yield an editable component instance and submit it when the block exits cleanly."""
        raw = self._inner.component(instance_id)
        baseline = _internal._copy_edit_value(raw)
        component = ComponentInstance._from_native(raw)
        yield component
        self._inner._commit_edit(baseline, component._inner)

    @contextmanager
    def edit_connection(
        self, /, source: tuple[str, str], destination: tuple[str, str]
    ) -> Generator[Connection, None, None]:
        """Edit a connection; assign ``midpoints`` or use ``append_midpoint()``."""
        raw = self._inner.connection(source, destination)
        baseline = _internal._copy_edit_value(raw)
        connection = Connection._from_native(raw)
        yield connection
        self._inner._commit_edit(baseline, connection._inner)

    @contextmanager
    def edit_constraints(self, /) -> Generator[list[Constraint], None, None]:
        """Yield the editable constraint list and submit it when the block exits cleanly."""
        raw = self._inner.constraints()
        baseline = _internal._copy_edit_value(raw)
        constraints = [Constraint._from_native(item) for item in raw]
        yield constraints
        self._inner._commit_edit(baseline, unwrap_sequence(constraints, Constraint))

    @contextmanager
    def edit_translations(self, /) -> Generator[Translations, None, None]:
        """Edit translations with ``set_entry()``, ``remove_entry()``, or assignment."""
        raw = self._inner.translations()
        baseline = _internal._copy_edit_value(raw)
        translations = Translations._from_native(raw)
        yield translations
        self._inner._commit_edit(baseline, translations._inner)

    @contextmanager
    def edit_foreground_decoration(
        self, /, decoration_id: str
    ) -> Generator[ForegroundDecoration, None, None]:
        """Yield an editable foreground decoration and submit it when the block exits cleanly."""
        raw = self._inner.foreground_decoration(decoration_id)
        baseline = _internal._copy_edit_value(raw)
        decoration = ForegroundDecoration._from_native(raw)
        yield decoration
        self._inner._commit_edit(baseline, decoration._inner)

    @contextmanager
    def edit_background_decoration(
        self, /, decoration_id: str
    ) -> Generator[BackgroundDecoration, None, None]:
        """Yield an editable background decoration and submit it when the block exits cleanly."""
        raw = self._inner.background_decoration(decoration_id)
        baseline = _internal._copy_edit_value(raw)
        decoration = BackgroundDecoration._from_native(raw)
        yield decoration
        self._inner._commit_edit(baseline, decoration._inner)

    @contextmanager
    def edit_global_settings(self, /) -> Generator[GlobalSettings, None, None]:
        """Commit changed settings on clean exit, raising HrafnixError on a conflict."""
        baseline, raw = self._inner._begin_global_settings_edit()
        settings = GlobalSettings._from_native(raw)
        yield settings
        self._inner._commit_global_settings_edit(baseline, settings._inner)

    def __repr__(self) -> str:
        return repr(self._inner)
