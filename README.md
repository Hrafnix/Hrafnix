# Hrafnix

[![Rust tests](https://github.com/Hrafnix/playground-hrafnix/actions/workflows/rust-test.yml/badge.svg?branch=main)](https://github.com/Hrafnix/playground-hrafnix/actions/workflows/rust-test.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/Hrafnix/playground-hrafnix#license)

Pronounced RAF-niks.

Hrafnix is an experimental Rust simulation engine.

## What's in here

It's a Cargo workspace with these crates:

- `hrafnix` – the command-line application.
- `hrafnix_common` – shared utilities, including floating-point helpers and project filesystem paths.
- `hrafnix_domain` – shared port types and connection rules, component sources, package metadata and versions, and immutable and editable drawing values.
- `hrafnix_shareable_string` – interned, thread-safe strings and translation maps.
- `hrafnix_keys` – strongly typed identifiers for stores, components, globals, parameters, variables, ports, and units.
- `hrafnix_message` – messages, object paths, and source spans used for diagnostics.
- `hrafnix_units` – unit definitions, conversions, and arithmetic.
- `hrafnix_datastore` – models hierarchical data as `CompileTime`, `Definition`, `Frozen`, and `Editable` values.
- `hrafnix_expression_engine` – converts datastore objects into inputs, evaluates their expressions, and returns computed data.
- `hrafnix_translation` – the application's built-in English translation catalog.
- `hrafnix_files` – project, model, and component files.
- `hrafnix_built_in_registry` – registry of the application's built-in components.
- `hrafnix_design` – editing, persistence, and validation for projects, models, and components.
- `hrafnix_python` – PyO3 bindings for the design API.

## Python API

With [uv](https://docs.astral.sh/uv/) and the Rust toolchain installed, run
these commands from the repository root. uv creates `.venv` with Python 3.11
or later and builds the local PyO3 bindings.

```sh
uv sync --locked
uv run --locked python
```

After changing Rust sources, rebuild the bindings with
`uv sync --locked --reinstall-package hrafnix`. To install without uv, use:

```sh
python -m pip install ./crates/hrafnix_python
```

```python
from hrafnix import Project

project = Project.create("demo", "demo")
project.save()
model = project.open_model("example.hxm")
model.name = "Example"
model.author = "Engineering"
model.save()

for diagnostic in model.validate():
    print(diagnostic.level, diagnostic.message)
```

Use `Project.open()` for existing projects and `open_component("example.hxc")`
for component definitions. Opening a missing document creates an in-memory
draft; it is not written until `save()` or `save_as()`. Both document types
support `reload()`, `revert_to_last_save()`, and `is_dirty`.

`validate(mode="full")` returns `Diagnostic` objects without saving. `"save"`
checks what `save()` enforces, `"structure"` also requires required ports to be
connected, `"expression"` only evaluates expressions, and `"full"` runs both
structure and expression checks. Failed design operations, including lookups of
missing components or connections, raise `HrafnixError` with a `diagnostics`
list.

Lookups such as `model.component(id)` and `model.connection(source,
destination)` return detached, editable copies. Submit an edited copy with the
matching `update_*` method, or edit inside a `with model.edit_*(...)` block,
which commits on clean exit.

Use `component.parameter_definitions()` to inspect the ordered definitions and
`component.update_parameter_definitions(...)` to submit replacements. Build
immutable definitions using the typed `ParameterDefinition` factory methods.
Defaults and parameter values are expressions, so string literals need quotes
(`'"Example"'`); `save()` does not evaluate expressions, so run `validate()` to
catch mistakes.

```python
from hrafnix import ParameterDefinition

component = project.open_component("example.hxc")
definitions = component.parameter_definitions()
definitions.append(ParameterDefinition.string("p_label", "Display label", '"Example"'))
component.update_parameter_definitions(definitions)
component.save()
```

Use `parameters.map(key)` or `parameters.table(key)` (plain or unit-bearing) to
edit structured values inside
`with model.edit_component(instance_id) as instance:` (through
`instance.parameters`). These views modify the editable parameter copy; use
`set_value()`, `set_rows()`, or `set_cell()` rather than mutating a bulk read.
Connection midpoints and translation entries are read-only snapshots. Assign a
replacement or use `wire.append_midpoint()`, `translations.set_entry()`, and
`translations.remove_entry()` inside their respective edit blocks.

The public Python wrappers in `crates/hrafnix_python/python/hrafnix/` have
inline type annotations for IDE completion and type checking. Keep the
private `_internal.pyi` stub in sync with changes to the Rust extension.

## Status

This is a personal playground project.

Don't expect much. This may not be stable anytime soon.

## Running the tests

```
cargo test --workspace
```

Run the Python integration tests from the repository root:

```sh
uv run --locked pytest
```

Check Python lint, formatting, and types without building the extension:

```sh
uv sync --locked --inexact --no-install-workspace
uv run --no-sync ruff check
uv run --no-sync ruff format --check
uv run --no-sync ty check
```

## License

Dual-licensed under MIT or Apache-2.0, whichever you prefer.
