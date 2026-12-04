# Hrafnix

[![Rust tests](https://github.com/Hrafnix/playground-hrafnix/actions/workflows/rust-test.yml/badge.svg?branch=main)](https://github.com/Hrafnix/playground-hrafnix/actions/workflows/rust-test.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/Hrafnix/playground-hrafnix#license)

Pronounced RAF-niks.

Hrafnix is an experimental Rust simulation engine.

## What's in here

It's a Cargo workspace split into twelve crates:

- `hrafnix` – the command-line application.
- `hrafnix_common` – shared utilities, such as floating-point helpers, used across the workspace.
- `hrafnix_shareable_string` – interned, thread-safe strings and translation maps.
- `hrafnix_keys` – strongly typed identifiers for stores, components, globals, parameters, variables, ports, and units.
- `hrafnix_message` – messages, object paths, and source spans used for diagnostics.
- `hrafnix_units` – unit definitions, conversions, and arithmetic.
- `hrafnix_datastore` – models hierarchical data as `CompileTime`, `Definition`, `Frozen`, and `Editable` values.
- `hrafnix_expression_engine` – converts datastore objects into inputs, evaluates their expressions, and returns computed data.
- `hrafnix_translation` – the application's built-in English translation catalog.
- `hrafnix_files` – project, model, and component files.
- `hrafnix_design` – editable project, model, and component authoring objects.
- `hrafnix_built_in_registry` – registry of the application's built-in components.

## Model/component editing prototype

`hrafnix_design` provides a library prototype, not a graphical editor. Create or
open a `Project`, then use `create_model` / `open_model` and
`create_component` / `open_component`. Relative document paths are resolved
against the project root (for example `models/example.hxm`).

Documents expose editable metadata, canvas instances, wires, decorations,
translations, and parameter/variable definitions. Components also expose icon
metadata, ports, and internal interface components. Instance parameters and model
global settings stay frozen; use `edit_parameters` / `merge_parameters` and
`edit_global_settings` / `merge_global_settings` to thaw and merge value edits.
Replace the frozen object explicitly when changing its schema.

Opening returns `(document, diagnostics)` so invalid semantic state can be
repaired. `validate()` reports current errors without writing; `save()` rejects
invalid drafts and otherwise atomically replaces the file, creating missing
parent directories. New documents are in-memory until saved, and creation rejects
existing paths. Later saves replace existing destinations; separately opened
documents use last-writer-wins behavior. Save the project manifest separately.
`snapshot()` builds independent file data with fresh hashes, and `is_modified()`
compares persisted content against the last successful load/save.
Port coordinates are capped to icon bounds and consecutive wire midpoint repeats
are collapsed in snapshots, matching file I/O. Source and image paths remain
unresolved; dependency loading, automatic interface refresh, undo/redo, and a GUI
are not part of this prototype.

Run an end-to-end example using an unused project directory:

```sh
cargo run -p hrafnix_design --example edit_design -- /path/to/new-project
```

The example creates a wired component and model, then reopens and edits the model.

## Status

This is a personal playground project.

Don't expect much. This may not be stable anytime soon.

## Running the tests

```
cargo test --workspace
```

## License

Dual-licensed under MIT or Apache-2.0, whichever you prefer.
