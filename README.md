# Hrafnix

[![Rust tests](https://github.com/Hrafnix/playground-hrafnix/actions/workflows/rust-test.yml/badge.svg?branch=main)](https://github.com/Hrafnix/playground-hrafnix/actions/workflows/rust-test.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/Hrafnix/playground-hrafnix#license)

Pronounced RAF-niks.

Hrafnix is an experimental Rust simulation engine.

## What's in here

It's a Cargo workspace with these crates:

- `hrafnix` – the command-line application.
- `hrafnix_common` – shared utilities, including floating-point helpers and project filesystem paths.
- `hrafnix_domain` – shared connection rules, component sources, package metadata and versions, and immutable/editable values for metadata, ports, connections, component instances, interface nodes, translations, and drawings.
- `hrafnix_design` – project, model, and user-component interfaces backed by independently lockable data. Documents support creation, coherent constant snapshots, validation, atomic saving, revisions, dirty status, and 100-edit undo/redo shared by cloned handles. Instance removal also removes attached connections in one undoable command. Connections use four directed endpoint IDs (first-match removal); duplicate pairs are rejected unless either port is an input multiport. Components also expose GUI, port, interface-node editing, and current required-port derivation.
- `hrafnix_shareable_string` – interned, thread-safe strings and translation maps.
- `hrafnix_keys` – strongly typed identifiers for stores, components, globals, parameters, variables, ports, and units.
- `hrafnix_message` – messages, object paths, and source spans used for diagnostics.
- `hrafnix_units` – unit definitions, conversions, and arithmetic.
- `hrafnix_datastore` – models hierarchical data as `CompileTime`, `Definition`, `Frozen`, and `Editable` values.
- `hrafnix_expression_engine` – converts datastore objects into inputs, evaluates their expressions, and returns computed data.
- `hrafnix_translation` – the application's built-in English translation catalog.
- `hrafnix_files` – project, model, and component files.
- `hrafnix_built_in_registry` – registry of the application's built-in components.

## Status

This is a personal playground project.

Don't expect much. This may not be stable anytime soon.

## Spring-mass API example

The project in `crates/hrafnix_design/examples/spring_mass` connects a fixed support,
a 100 N/m spring, and a 1 kg mass initially displaced by 0.1 m.

```sh
cargo run -p hrafnix_design --example spring_mass
```

The example demonstrates frozen parameter edits, detached snapshots, shared handles,
interning, duplicate rejection, topology commands, revisions, and undo/redo. It also
creates a temporary reusable `.hxc` definition and containing `.hxm`, validates and
saves both, then reopens, forks alternatives, and copies document data to a second project
before cleaning up.
Checked-in project files are unchanged; it does not run a solver.

Frontend adapters can poll `status().revision()` or use `snapshot_with_status()` for
a coherent snapshot and revision together. Failed/no-op commands leave revisions
and redo history unchanged. Effective edits, undo/redo, and saves that clear dirty
state advance the revision. History is session-local and retains affected field
snapshots, not files; reopening a document starts fresh history. `create` persists
an empty document without replacing existing paths. `save` uses the file layer's
write-scope validation (allowing incomplete required connections); `validate`
checks full current-state requirements. Source hashes/groups still describe the
original opened file; conversions derive current versions, flags, groups, and hashes.

`clone()` remains a shared document handle. Use `fork(new_filename)` to copy current
state into independent field locks with revision zero, empty history, and dirty
(unsaved) status. Forking does no file/cache I/O and requires a different filename
in the same project. Its first `save()` exclusively creates that destination,
refusing to overwrite an existing path; later saves update it. Component forks
rebind their root provenance so generated instances reference the new `.hxc`;
nested references stay unchanged. Project resources and immutable backing values
remain safely shared, and original source hashes/groups remain origin information.

`copy_to_project(target_project, filename)` makes an independent, unsaved copy of
the current model or component data using the target project's string store.
Copying does no file/cache I/O and performs no merging; explicit `save()` creates
or replaces the destination document outright. Component root provenance changes
to the target filename, but nested references and expressions stay unchanged.
Dependencies, assets, project metadata, and other files are not copied automatically.
Previously opened destination handles retain their own editing state; reopen after
saving to read the replaced file.

## Running the tests

```
cargo test --workspace
```

## License

Dual-licensed under MIT or Apache-2.0, whichever you prefer.
