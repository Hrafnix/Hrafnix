"""Shared public type aliases for the Hrafnix Python API."""

from os import PathLike
from typing import Literal

ProjectPath = str | PathLike[str]
# "save": what save() enforces; "structure": also requires required ports to be
# connected; "expression": evaluates expressions only; "full": structure and expression.
ValidationMode = Literal["save", "structure", "expression", "full"]
Rotation = Literal[0, 90, 180, 270]
SourceKind = Literal["builtin", "file", "external_file"]
ImageFit = Literal["contain", "cover", "fill"]
ItemKind = Literal[
    "boolean",
    "choice",
    "file",
    "folder",
    "integer",
    "map",
    "number",
    "number_with_units",
    "string",
    "table",
    "table_with_units",
    "unit",
    "separator",
]
PortRole = Literal[
    "input",
    "output",
    "power-c",
    "power-q",
    "bidirectional-signal",
    "power-c-multi",
    "power-q-multi",
    "power-read",
    "input-multi",
    "petri-net-c",
    "petri-net-q",
    "petri-net-c-multi",
    "petri-net-q-multi",
]
Scalar = str | bool | int | float
DiagnosticLevel = Literal["debug", "info", "warning", "error"]
ColumnRequirement = Literal[
    "none",
    "constant_or_increasing",
    "increasing",
    "constant_or_decreasing",
    "decreasing",
    "constant",
]

__all__ = [
    "ColumnRequirement",
    "DiagnosticLevel",
    "ImageFit",
    "ItemKind",
    "PortRole",
    "ProjectPath",
    "Rotation",
    "Scalar",
    "SourceKind",
    "ValidationMode",
]
