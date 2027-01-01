"""Typed project operations over the native bindings."""

from __future__ import annotations

import asyncio
from typing import NoReturn, final

from . import _component, _internal, _model, _results, _workflows
from ._builtins import BuiltinComponentInfo
from ._copying import NotCopyable
from ._types import ProjectPath

__all__ = ["Project"]


@final
class Project(NotCopyable):
    """A Hrafnix project rooted at a directory with a hrafnix.toml manifest."""

    __slots__ = ("_inner",)
    _copy_error = "Project is a shared project handle and cannot be copied"
    _inner: _internal.Project

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Use Project.open() or Project.create()")

    @staticmethod
    def _from_native(inner: _internal.Project) -> Project:
        project = object.__new__(Project)
        project._inner = inner
        return project

    @staticmethod
    def open(working_directory: ProjectPath) -> Project:
        """Open a project from an existing manifest."""
        return Project._from_native(_internal.Project.open(working_directory))

    @staticmethod
    def create(working_directory: ProjectPath, name: str) -> Project:
        """Create a project draft; call save() to write its manifest."""
        return Project._from_native(_internal.Project.create(working_directory, name))

    def save(self, /) -> None:
        """Write the project manifest."""
        self._inner.save()

    @property
    def working_directory(self) -> str:
        """Return the absolute project root."""
        return self._inner.working_directory

    @property
    def manifest_path(self) -> str:
        """Return the absolute manifest path."""
        return self._inner.manifest_path

    @property
    def models_dir(self) -> str:
        """Return the absolute models directory path."""
        return self._inner.models_dir

    @property
    def components_dir(self) -> str:
        """Return the absolute components directory path."""
        return self._inner.components_dir

    @property
    def data_dir(self) -> str:
        """Return the absolute data directory path."""
        return self._inner.data_dir

    @property
    def dependencies_dir(self) -> str:
        """Return the absolute dependencies directory path."""
        return self._inner.dependencies_dir

    @property
    def results_dir(self) -> str:
        """Return the absolute results directory path."""
        return self._inner.results_dir

    @property
    def dependencies(self) -> dict[str, str]:
        """Return declared package dependencies keyed by project key."""
        return self._inner.dependencies

    @property
    def name(self) -> str:
        """Return the package name."""
        return self._inner.name

    @name.setter
    def name(self, value: str) -> None:
        self._inner.name = value

    @property
    def version(self) -> str:
        """Return the package version as major.minor.patch."""
        return self._inner.version

    @version.setter
    def version(self, value: str) -> None:
        self._inner.version = value

    def list_model_files(self, /) -> list[str]:
        """List saved local model filenames."""
        return self._inner.list_model_files()

    def list_component_files(self, /) -> list[str]:
        """List saved local component filenames."""
        return self._inner.list_component_files()

    def list_result_files(self, /) -> list[str]:
        """List saved .hxr result folders and .hxrc result files under results/simulation/."""
        return self._inner.list_result_files()

    def open_result(self, /, file_name: str) -> _results.SimulationResult:
        """Open a saved .hxr or .hxrc simulation result under results/simulation/."""
        return _results.SimulationResult._from_native(
            self._inner.open_result(file_name)
        )

    def open_model(self, /, file_name: str) -> _model.Model:
        """Open a local .hxm file, or start a draft if it does not exist."""
        return _model.Model._from_native(self._inner.open_model(file_name))

    def open_component(self, /, file_name: str) -> _component.Component:
        """Open a local .hxc file, or start a draft if it does not exist."""
        return _component.Component._from_native(self._inner.open_component(file_name))

    def list_builtin_plugins(self, /) -> list[str]:
        """Return all registered built-in plugin identifiers in ascending lexical order."""
        return self._inner.list_builtin_plugins()

    def list_builtin_components(
        self, /, plugin: str | None = None
    ) -> list[BuiltinComponentInfo]:
        """List all registered built-in components, optionally filtered by plugin name."""
        return [
            BuiltinComponentInfo._from_native(item)
            for item in self._inner.list_builtin_components(plugin)
        ]

    def list_builtin_versions(self, /, plugin: str, component_key: str) -> list[int]:
        """Return a built-in component's registered versions in ascending numeric order."""
        return self._inner.list_builtin_versions(plugin, component_key)

    def get_builtin_component(
        self, /, plugin: str, component_key: str, version: int | None = None
    ) -> BuiltinComponentInfo:
        """Return one registered built-in component, defaulting to its latest version."""
        return BuiltinComponentInfo._from_native(
            self._inner.get_builtin_component(plugin, component_key, version)
        )

    def search_builtin_components(self, /, query: str) -> list[BuiltinComponentInfo]:
        """Return latest built-in versions matching every query word in English."""
        return [
            BuiltinComponentInfo._from_native(item)
            for item in self._inner.search_builtin_components(query)
        ]

    def simulate(
        self,
        /,
        model: str,
        threads: int = 0,
        single_file: bool = False,
    ) -> _workflows.SimulateReport:
        """Simulate the given saved model file on disk synchronously."""
        return _workflows.SimulateReport._from_native(
            self._inner.simulate(model, threads, single_file)
        )

    async def simulate_async(
        self,
        /,
        model: str,
        threads: int = 0,
        single_file: bool = False,
    ) -> _workflows.SimulateReport:
        """Simulate the given saved model file on disk without blocking the event loop."""
        return await asyncio.to_thread(self.simulate, model, threads, single_file)

    def test(
        self,
        /,
        test: str | None = None,
        case: str | None = None,
        threads: int = 0,
        update: bool = False,
        keep_results: bool = False,
    ) -> _workflows.TestReport:
        """Run saved project baseline tests on disk (or refresh baselines when update=True) synchronously."""
        return _workflows.TestReport._from_native(
            self._inner.test(test, case, threads, update, keep_results)
        )

    async def test_async(
        self,
        /,
        test: str | None = None,
        case: str | None = None,
        threads: int = 0,
        update: bool = False,
        keep_results: bool = False,
    ) -> _workflows.TestReport:
        """Run saved project baseline tests on disk without blocking the event loop."""
        return await asyncio.to_thread(
            self.test, test, case, threads, update, keep_results
        )

    def __repr__(self) -> str:
        return repr(self._inner)
