"""Typed project operations over the native bindings."""

from __future__ import annotations

from os import PathLike
from typing import NoReturn, Union, final

from . import _component, _internal, _model

_ProjectPath = Union[str, PathLike[str]]

__all__ = ["Project"]


@final
class Project:
    """A Hrafnix project rooted at a directory with a hrafnix.toml manifest."""

    __slots__ = ("_inner",)
    _inner: _internal.Project

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Use Project.open() or Project.create()")

    @staticmethod
    def _from_native(inner: _internal.Project) -> Project:
        project = object.__new__(Project)
        project._inner = inner
        return project

    @staticmethod
    def open(working_directory: _ProjectPath) -> Project:
        """Open a project from an existing manifest."""
        return Project._from_native(_internal.Project.open(working_directory))

    @staticmethod
    def create(working_directory: _ProjectPath, name: str) -> Project:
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

    def open_model(self, /, file_name: str) -> _model.Model:
        """Open a local .hxm file, or start a draft if it does not exist."""
        return _model.Model._from_native(self._inner.open_model(file_name))

    def open_component(self, /, file_name: str) -> _component.Component:
        """Open a local .hxc file, or start a draft if it does not exist."""
        return _component.Component._from_native(self._inner.open_component(file_name))

    def __repr__(self) -> str:
        return repr(self._inner)
