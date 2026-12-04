//! Project, model, and component files.
//!
//! Project manifests (`hrafnix.toml`) require a top-level `file-version = "1"`
//! string and a `[package]` table with required string `name` and `version`
//! fields. Unknown fields, duplicate keys, and unsupported or non-string file
//! versions are rejected. Package versions such as `"3.2.1"` are parsed into
//! [`hrafnix_common::project::PackageVersion`], with unsigned 16-bit major, minor, and patch
//! components via [`str::parse`]. Exactly three decimal components are required; leading zeros,
//! prerelease suffixes, and build metadata are rejected. Writers emit
//! `major.minor.patch` strings. Package metadata is stored in
//! [`data::project::ProjectPackage`], accessed through
//! [`data::project::ProjectFile::package`].
//! Names are validated as [`hrafnix_keys::ProjectKey`] identifiers: an unscoped
//! name or `@scope/name`, with each segment having 1-64 characters, starting with
//! a lowercase ASCII letter, and containing only lowercase ASCII letters,
//! digits, underscores, and hyphens. Reserved device names are rejected on all
//! platforms. Valid names are preserved unchanged and serialized as plain strings.
//!
//! An optional top-level `[dependencies]` table maps validated project names to
//! exact package version strings, for example `"@scope/sensors" = "1.2.3"`.
//! Dependencies use the same name and version validation as `[package]` and are
//! available through [`data::project::ProjectFile::dependencies`] in key order.
//! Readers drop self-dependencies after validation; writers omit them from the output.
//! Omitted and empty tables both mean no dependencies; writers omit empty tables.
//! Version ranges, local paths, and Git sources are not supported. Dependency
//! declarations are stored without downloading or resolving packages.
//!
//! Model and component documents use a string `"file-version"` tag and a named
//! `"model"` or `"component"` object containing metadata. Version 1 is currently
//! supported. Readers accept a leading UTF-8 BOM and reject unknown fields.
//! Model and component documents and their struct contents must be JSON objects;
//! positional arrays are rejected.
//! Model and component contents require `foreground_decorations` and
//! `background_decorations` arrays, including when those arrays are empty.
//! Model and component contents also require a `connections` array, including
//! when empty. Each connection has plain-string `from_component`, `from_port`,
//! `to_component`, and `to_port` identifiers validated as component and port
//! keys, and a `line` object with a required `midpoints` array. Midpoints use
//! signed 32-bit integer `x` and `y` drawing coordinates and retain their order;
//! consecutive repeats of the same midpoint are collapsed into one.
//! Connections have no style field. Each endpoint must name a component instance
//! (or, in component files, an interface component) and one of its ports: an
//! instance's saved snapshot `ports`, or an interface component's `port`. Unknown
//! endpoints are reported as validation errors.
//! Model and component contents require a `components` array, including when
//! empty. Each instance has a unique plain-string component `id`, a `position`
//! in signed 32-bit drawing coordinates, `gui_metadata`, `ports`, and an ordered
//! `parameters` array with embedded definitions and frozen expression values.
//! Its `source` is tagged with `"type": "file"` (string `path`),
//! `"type": "external_file"` (string `path` and required `package` object with
//! required string `name` and `version` object containing unsigned 16-bit `major`,
//! `minor`, and `patch` integers), or `"type": "builtin"` (string `name` and
//! unsigned 32-bit `version`). File sources have no standalone version. Source versions
//! and paths are stored unchanged without resolution; package names are validated
//! as project keys. GUI metadata and parameters are saved snapshots, not loaded
//! from the referenced source.
//! Component contents additionally require an `interface_components` array,
//! including when empty. Each entry has a plain-string component `id`, a `port`
//! referencing a port in the containing component's `ports`, a
//! signed 32-bit `position` object (`x` and `y`), and an unsigned 16-bit `rotation`
//! rounded and written like GUI rotations. IDs must be unique across both
//! `components` and `interface_components`, and each exposed port may be
//! referenced by at most one interface component. Reading a component or model
//! file returns both the loaded data and any semantic or canvas validation errors
//! (duplicate component or port IDs, unknown or duplicate interface port
//! references, connections to unknown components or ports, or overlapping
//! foreground decorations, components, interface components, and connection
//! midpoints) so callers can surface them for repair.
//! Overlaps are aggregated into one error per file with the total overlapping-pair
//! count in [`hrafnix_message::message::Message::occurrence_count`] and the first pair
//! in canvas iteration order as translation parameters. Counting indexes both
//! drawing axes without enumerating every overlapping pair. Writing rejects files
//! while those errors remain. An interface component exposes one
//! internal connection point using its `port` identifier. Its connection role
//! comes from the referenced port definition; no separate type is saved.
//! For example, `{"id":"inlet","port":"flow","position":{"x":0,"y":20},"rotation":0}`
//! can be connected with `from_component: "inlet"` and `from_port: "flow"`
//! (or the corresponding `to_` fields). Interface placement and wiring affect
//! the file hash but not the external interface hash. Models have no interface components.
//! Component contents also require a `gui_metadata` object with `dimensions`
//! (`width` and `height` as unsigned 16-bit integers) and an `icon` path string.
//! Icon paths are stored unchanged, without opening or resolving them.
//! GUI metadata requires a `rotation` in unsigned 16-bit integer clockwise degrees
//! about the center of the icon bounds. Readers round to the nearest 90 degrees,
//! with halfway values rounded clockwise and full turns wrapped to zero.
//! Writers emit only 0, 90, 180, or 270. Dimensions and port locations remain
//! unrotated; rotation applies to the icon and ports together and contributes
//! to GUI interface hashes.
//! Component definitions and saved instances require a `ports` array alongside
//! `gui_metadata`, including when empty. Port IDs must be unique within each
//! definition or snapshot. Each port has a plain-string `id` validated as a
//! [`hrafnix_keys::PortKey`], a plain-string `type`, and a required `gui_metadata`
//! object containing a `location` object with unsigned
//! 16-bit `x` and `y` drawing coordinates. Readers and writers cap `x` to the
//! containing component's declared icon width and `y` to its height.
//! For example, `{"id":"flow","type":"input","gui_metadata":{"location":{"x":0,"y":20}}}`.
//! Port definitions live in [`data::port`], independently of component drawing
//! metadata. Port identities, types, and drawing metadata contribute to interface hashes.
//! The previous `gui_metadata.ports` and direct port `location` fields are rejected.
//! Model and component contents require a `translations` object with a source
//! `language` string and a `translations` object mapping original text to target
//! language codes and translated strings. Both fields are required, even for an
//! empty translation table. Duplicate keys and language codes are rejected.
//! Model and component contents also require ordered `parameter_definition` and
//! `variable_definition` arrays, including when empty. Items have a plain-string
//! `key` validated as a parameter (`p_`) or variable (`v_`) key, a snake-case
//! `type`, and inline definition fields. Duplicate item keys are rejected.
//! Definitions retain descriptions, constraints, units, and default expressions;
//! these arrays describe the schema rather than storing evaluated values.
//! Model contents also require a `global_settings` array, including when empty.
//! Each item has a unique plain-string `g_` key, a snake-case `type`, an embedded
//! `definition`, and frozen value fields. Global settings preserve definition
//! order, and values must match their embedded definitions.
//! Frozen tables require a `parameter` string (empty for local rows) alongside
//! their `rows`. Unit-aware tables also require a `units` array with exactly one
//! string per defined column. Inside maps, table values are objects with
//! `parameter` and `rows`, plus `units` for unit-aware tables; bare row arrays
//! are not accepted.
//! Every text decoration property is required and sits directly inside its
//! text object. Background decoration kinds are plain strings such as
//! `"Frame"`. Font sizes are plain integers in hundredths of a drawing unit
//! (`1234` means `12.34`); decimal and exponent values are rejected.
//!
//! File-data constructors are crate-private except for [`data::project::ProjectFile::new`],
//! which supports creating project manifests. Authoring tools use [`builder`] to
//! produce fresh immutable snapshots. Callers can also obtain data through the
//! readers and inspect it through public getter accessors.
//! [`hrafnix_common::project::PackageVersion::from_parts`] remains public for reader input.
//! Package metadata for component reader input can be cloned from
//! [`data::project::ProjectFile::package`].
//! String-bearing file-data types expose `launder(&mut self, store)` to intern
//! their strings recursively in place, preserving values, ordering, paths, and hashes.
//!
//! The public read and write functions live in [`formats::project`], [`formats::model`], and
//! [`formats::component`].
//! JSON and TOML readers and writers live under [`scheme`], with version-1 readers grouped
//! in [`scheme::reader::v1`] and current-format writers in [`scheme::writer`].
//! File-version dispatch lives in [`scheme::reader`]; in-memory file-data types
//! live under [`data`].
//! Writers consume the file data and atomically replace the destination with
//! pretty-printed TOML for projects or JSON without a final newline for models
//! and components. Reads and writes are limited to 256 MiB.
//! Model and component readers compute `file_hash` from all validated data using
//! field-by-field BLAKE3 encoding, not from JSON bytes. Whitespace, object key order, and a
//! leading BOM do not affect these hashes; ordered arrays retain their order.
//! Component hashes include the loaded source provenance, like `interface_hash`.
//! Hashes are read-time snapshots and are not serialized.

// Test code favors clarity and brevity over the strictness we require of library code:
// panicking helpers (`unwrap`/`expect`/indexing/`panic!`) and approximate float comparisons
// are idiomatic and expected in tests.
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::float_cmp,
        clippy::as_conversions,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        clippy::unreadable_literal,
        clippy::unnecessary_wraps,
        clippy::similar_names,
        clippy::arithmetic_side_effects
    )
)]

/// Snapshot builders for authoring tools.
pub mod builder;
/// Shared file I/O and localized diagnostics.
mod common;
/// In-memory project, model, component, and nested file-data types.
pub mod data;
/// Public file-format reading and writing.
pub mod formats;
/// Versioned TOML project and JSON model and component schemas.
pub mod scheme;
