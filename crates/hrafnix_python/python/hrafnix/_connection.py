"""Shared helpers for connection lookup."""

from __future__ import annotations

from . import _internal

__all__: list[str] = []


def find_connection(
    connections: list[_internal.Connection],
    source: tuple[str, str],
    destination: tuple[str, str],
) -> _internal.Connection:
    """Return the connection with the given directed endpoints or raise KeyError."""
    for connection in connections:
        if connection.source == source and connection.destination == destination:
            return connection
    raise KeyError(f"no connection from {source} to {destination}")
