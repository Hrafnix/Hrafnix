"""Typed built-in component registry metadata over the native bindings."""

from __future__ import annotations

from typing import Literal, NoReturn, final

from . import _internal
from ._constraint import Constraint
from ._copying import ImmutableCopy
from ._definitions import ParameterDefinition, VariableDefinition
from ._interface import Port

__all__ = ["BuiltinComponentInfo"]


@final
class BuiltinComponentInfo(ImmutableCopy):
    """Read-only metadata for a registered built-in component version."""

    __slots__ = ("_inner",)
    _inner: _internal.BuiltinComponentInfo

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("Query BuiltinComponentInfo through Project")

    @staticmethod
    def _from_native(inner: _internal.BuiltinComponentInfo) -> BuiltinComponentInfo:
        info = object.__new__(BuiltinComponentInfo)
        info._inner = inner
        return info

    @property
    def plugin(self) -> str:
        """Return the owning plugin identifier."""
        return self._inner.plugin

    @property
    def component_key(self) -> str:
        """Return the component key within its plugin."""
        return self._inner.component_key

    @property
    def version(self) -> int:
        """Return the numeric component version."""
        return self._inner.version

    @property
    def category(self) -> str:
        """Return the component category."""
        return self._inner.category

    @property
    def display_name(self) -> str:
        """Return the human-readable component display name."""
        return self._inner.display_name

    @property
    def description(self) -> str:
        """Return the component description."""
        return self._inner.description

    @property
    def search_terms(self) -> list[str]:
        """Return search keywords associated with the component."""
        return self._inner.search_terms

    @property
    def minimum_version(self) -> str:
        """Return the minimum Hrafnix version required by this component."""
        return self._inner.minimum_version

    @property
    def deprecated(self) -> bool:
        """Return whether this component or version is deprecated."""
        return self._inner.deprecated

    @property
    def deprecation_scope(self) -> Literal["component", "version"] | None:
        """Return whether deprecation applies to the component or only this version."""
        return self._inner.deprecation_scope

    @property
    def deprecation_reason(self) -> str | None:
        """Return the deprecation reason, if deprecated."""
        return self._inner.deprecation_reason

    @property
    def removal_version(self) -> str | None:
        """Return the planned removal version, if deprecated."""
        return self._inner.removal_version

    @property
    def suggested_action(self) -> str | None:
        """Return the suggested migration action, if deprecated."""
        return self._inner.suggested_action

    @property
    def suggested_component(self) -> str | None:
        """Return the suggested replacement component, if deprecated."""
        return self._inner.suggested_component

    @property
    def port_ids(self) -> list[str]:
        """Return the component's exposed port identifiers."""
        return self._inner.port_ids

    @property
    def parameter_keys(self) -> list[str]:
        """Return the component's parameter keys."""
        return self._inner.parameter_keys

    @property
    def ports(self) -> list[Port]:
        """Return the component's exposed ports."""
        return [Port._from_native(item) for item in self._inner.ports]

    @property
    def parameters(self) -> list[ParameterDefinition]:
        """Return the component's parameter definitions."""
        return [
            ParameterDefinition._from_native(item) for item in self._inner.parameters
        ]

    @property
    def variables(self) -> list[VariableDefinition]:
        """Return the component's variable definitions."""
        return [VariableDefinition._from_native(item) for item in self._inner.variables]

    @property
    def constraints(self) -> list[Constraint]:
        """Return the component's declarative constraints."""
        return [Constraint._from_native(item) for item in self._inner.constraints]

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, BuiltinComponentInfo):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
