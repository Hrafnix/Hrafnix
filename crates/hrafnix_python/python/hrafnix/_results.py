"""Typed Zarr simulation result reader wrappers over the native bindings."""

from __future__ import annotations

import os
from typing import NoReturn, final

from . import _internal
from ._copying import NotCopyable

__all__ = ["ResultPortInfo", "SimulationResult", "open_result"]


@final
class ResultPortInfo(NotCopyable):
    """Metadata describing one recorded component port inside a Zarr simulation result."""

    __slots__ = ("_inner",)
    _copy_error = "ResultPortInfo cannot be copied"
    _inner: _internal.ResultPortInfo

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("ResultPortInfo is returned by SimulationResult.list_ports()")

    @staticmethod
    def _from_native(inner: _internal.ResultPortInfo) -> ResultPortInfo:
        info = object.__new__(ResultPortInfo)
        info._inner = inner
        return info

    @property
    def component(self) -> str:
        """Return the hierarchical component path joined with '/'."""
        return self._inner.component

    @property
    def port(self) -> str:
        """Return the port identifier on the component."""
        return self._inner.port

    @property
    def subport(self) -> int | None:
        """Return the dense multiport subport index, or None for single ports."""
        return self._inner.subport

    @property
    def node_id(self) -> int:
        """Return the backing runtime simulation node identifier."""
        return self._inner.node_id

    @property
    def node_kind(self) -> str:
        """Return the runtime node domain kind."""
        return self._inner.node_kind

    @property
    def port_type(self) -> str:
        """Return the port connection role identifier."""
        return self._inner.port_type

    @property
    def connected(self) -> bool:
        """Return whether this port was connected to another endpoint."""
        return self._inner.connected

    @property
    def variables(self) -> list[str]:
        """Return the sorted variable names recorded under this port."""
        return self._inner.variables

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class SimulationResult(NotCopyable):
    """Read-only handle to a Zarr v3 simulation result store in a project's results/ directory."""

    __slots__ = ("_inner",)
    _copy_error = "SimulationResult is a store handle and cannot be copied"
    _inner: _internal.SimulationResult

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Use Project.open_result() to open a SimulationResult")

    @staticmethod
    def _from_native(inner: _internal.SimulationResult) -> SimulationResult:
        result = object.__new__(SimulationResult)
        result._inner = inner
        return result

    @property
    def path(self) -> str:
        """Return the absolute filesystem path to the .hxr folder or .hxrc container."""
        return self._inner.path

    @property
    def display_name(self) -> str:
        """Return the model display name recorded in root metadata."""
        return self._inner.display_name

    @property
    def start_time(self) -> float:
        """Return the simulation start time in seconds."""
        return self._inner.start_time

    @property
    def stop_time(self) -> float:
        """Return the simulation stop time in seconds."""
        return self._inner.stop_time

    @property
    def time_step(self) -> float:
        """Return the fixed simulation time step in seconds."""
        return self._inner.time_step

    @property
    def total_samples(self) -> int:
        """Return the total number of recorded time samples."""
        return self._inner.total_samples

    @property
    def snapshot_model_path(self) -> str | None:
        """Return the project-relative path of the snapshotted model, if stored."""
        return self._inner.snapshot_model_path

    @property
    def snapshot_manifest(self) -> str | None:
        """Return the captured hrafnix.toml contents, if stored."""
        return self._inner.snapshot_manifest

    def snapshot_files(self, /) -> dict[str, str]:
        """Return captured model and component files keyed by project-relative path."""
        return self._inner.snapshot_files()

    def time(self, /, start: int | None = None, stop: int | None = None) -> list[float]:
        """Read the /time array (in seconds), optionally sliced to [start:stop]."""
        return self._inner.time(start, stop)

    def list_ports(self, /) -> list[ResultPortInfo]:
        """List all recorded component ports and their variable names."""
        return [ResultPortInfo._from_native(item) for item in self._inner.list_ports()]

    def read_variable(
        self,
        /,
        component: str,
        port: str,
        variable: str,
        subport: int | None = None,
        start: int | None = None,
        stop: int | None = None,
    ) -> list[float]:
        """Read one variable time series for (component, port, variable)."""
        return self._inner.read_variable(
            component, port, variable, subport, start, stop
        )

    def read_port(
        self,
        /,
        component: str,
        port: str,
        subport: int | None = None,
        start: int | None = None,
        stop: int | None = None,
    ) -> dict[str, list[float]]:
        """Read all variables recorded on (component, port) as a dict."""
        return self._inner.read_port(component, port, subport, start, stop)

    def __repr__(self) -> str:
        return repr(self._inner)


def open_result(path: str | os.PathLike[str], /) -> SimulationResult:
    """Open a .hxr result folder or .hxrc single-file result container from any path outside a project."""
    return SimulationResult._from_native(_internal.open_result(os.fspath(path)))
