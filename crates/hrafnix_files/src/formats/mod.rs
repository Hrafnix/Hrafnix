//! Public file-format reading and writing.
//!
//! See [`project`] for the `hrafnix.toml` manifest format.
//!
//! # Model and component documents
//!
//! Model and component documents use a string `"file-version"` tag and a named
//! `"model"` or `"component"` object containing metadata. Version 1 is currently
//! supported. Readers accept a leading UTF-8 BOM and reject unknown fields.
//! Model and component documents and their struct contents must be JSON objects;
//! positional arrays are rejected. Writers atomically replace the destination
//! with pretty-printed JSON without a final newline.
//! Validation and writes require component instances, interfaces, and both
//! decoration layers to share a single ID namespace within each document.
//!
//! Model and component reads and writes accept only a file name directly within
//! `<root>/models/` ending in `.hxm` and `<root>/components/` ending in `.hxc`,
//! respectively. The stem must be 1-64 characters, start with `a-z`, and continue
//! with `a-z`, `0-9`, or `_`, using the same character set as component keys.
//! Unlike component keys, stems are limited to 64 characters and may start with
//! a single letter followed by `_` or match a reserved key word. Lowercase-only
//! names keep case-insensitive file systems from aliasing distinct names. Windows reserved
//! device names (such as `con.hxm` or `com1.hxc`) are rejected on every platform.
//!
//! ## Minimum Hrafnix versions
//!
//! Metadata retains required unsigned 16-bit `minimum-version-major` and
//! `minimum-version-minor` fields. In memory these form a shared
//! [`hrafnix_domain::minimum_version::MinimumVersion`].
//! Model and component files always use the lowest version able to open them:
//! the current file format's requirement (Hrafnix 0.1 for version 1), raised only
//! to the highest complete version required by the file's saved child instances,
//! ordered by major first and then minor. The saved file-level value is replaced
//! on read rather than preserved, so removing or downgrading a child lowers the
//! requirement again. Writers persist the derived value. Derivation happens before
//! file and component interface hashes are computed. Instance metadata snapshots
//! keep their child's saved requirement.
//!
//! After loading, reads reject files whose derived requirement is newer than the
//! running build
//! ([`MinimumVersion::CURRENT`](hrafnix_domain::minimum_version::MinimumVersion::CURRENT)),
//! which happens when a saved child instance needs a newer Hrafnix. Unsupported
//! formats are already rejected by the `file-version` tag before loading.
//!
//! ## Interface and instance hashes
//!
//! Components and saved instances share one interface hash covering metadata
//! (display name, description, author, and minimum version), GUI dimensions and
//! icon, ports, parameter definitions, and required-port groups. A file-backed
//! instance whose snapshot matches its child component has the same interface hash,
//! so a mismatch signals that the child's externally visible definition changed.
//! Internal-only child edits and component source provenance contribute only to
//! the component file hash. Each instance also has an instance hash combining its
//! interface hash with its source and rotation.
//!
//! ## Decorations and text
//!
//! Model and component contents require `foreground_decorations` and
//! `background_decorations` arrays, including when those arrays are empty.
//! Every text decoration property is required and sits directly inside its
//! text object. Background decoration kinds are plain strings such as
//! `"Frame"`. Font sizes are plain integers in hundredths of a drawing unit
//! (`1234` means `12.34`); decimal and exponent values are rejected.
//!
//! ## Connections
//!
//! Model and component contents also require a `connections` array, including
//! when empty. Each connection has plain-string `source_component`, `source_port`,
//! `destination_component`, and `destination_port` identifiers validated as component and port
//! keys, and a `line` object with a required `midpoints` array. Midpoints use
//! signed 32-bit integer `x` and `y` drawing coordinates and retain their order;
//! consecutive repeats of the same midpoint are collapsed into one.
//! Connections have no style field. Each endpoint must name a component instance
//! (or, in component files, an interface component) and one of its ports: an
//! instance's saved snapshot `ports`, or an interface component's `port`. Unknown
//! endpoints are reported as validation errors.
//!
//! ## Component instances
//!
//! Model and component contents require a `components` array, including when
//! empty. Each instance has a unique plain-string component `id`, a `position`
//! in signed 32-bit drawing coordinates, `gui_metadata`, `ports`, and an ordered
//! `parameters` array with embedded definitions and frozen expression values.
//! Instances have no separate name or description; they show the snapshot
//! `metadata` described below, and the previous top-level `display_name` and
//! `description` fields are rejected.
//! A required `required_port_groups` array saves alternative required-port IDs.
//! Connecting any member satisfies that group; an ungrouped required port must
//! be connected individually. Groups must be nonempty, contain unique existing
//! required ports of exactly the same type, and not duplicate or contain another
//! group (overlapping non-subset groups are valid). Each repeated copy of a
//! group is reported once; the first copy still applies. Groups that contain or
//! are contained by another group are each reported, but only the contained
//! group applies, because it implies the larger one; members of redundant groups
//! are never required individually. Readers sort group members
//! and groups by ID, matching derived component groups, and writers emit that order.
//! A required sibling `rotation` field stores unsigned 16-bit clockwise degrees
//! about the center of the instance's icon bounds. Readers round to the nearest
//! 90 degrees, with halfway values rounded clockwise and full turns wrapped to zero.
//! Writers emit only 0, 90, 180, or 270. Dimensions and port locations remain
//! icon-local and unrotated; the instance's rotation applies to both together.
//! Rotation contributes to instance and parent file hashes, not the interface hash, and changes
//! the instance's canvas bounds without rotating its saved position.
//! Each instance also requires a `metadata` object with the same schema and
//! kebab-case fields as file metadata (`display-name`, `description`, `author`,
//! `minimum-version-major`, `minimum-version-minor`), containing a snapshot of
//! its child definition's metadata. The minimum version is the child's effective
//! requirement, including its descendants. When saving a file-backed instance,
//! copy this object from the child file's metadata. Known built-ins replace any
//! saved metadata with their registry definition's display name, description,
//! and minimum version, and an empty author. They also replace saved dimensions,
//! icon (always `{"type":"builtin"}`), ports, and parameter definitions from the
//! definition. Saved parameter values are merged into the definition's defaults
//! where the saved and registry item definitions are merge compatible; other saved
//! values are dropped. Unknown built-ins and file-backed
//! sources retain the explicitly supplied snapshot; referenced files are not opened.
//! Missing or unknown metadata fields are rejected rather than defaulted. Instance
//! metadata contributes to interface, instance, and parent file hashes.
//! Its `source` is tagged with `"type": "file"` (string `path`),
//! `"type": "external_file"` (string `path` and required `package` object with
//! required string `name` and `version` object containing unsigned 16-bit `major`,
//! `minor`, and `patch` integers), or `"type": "builtin"` (required string `plugin`
//! and `component_key`, and unsigned 32-bit `version`). Built-in plugin and component
//! identifiers follow component-key validation rules; the former `name` field is
//! not accepted. For example, `{"type":"builtin","plugin":"builtin","component_key":"clock","version":1}`.
//! File sources have no standalone version. Source versions
//! and paths are stored unchanged without resolution; package names are validated
//! as project keys. File and external file source paths must be component file
//! names directly within `components/`, following the same `.hxc` file name rules
//! as component reads and writes; invalid paths are reported by validation rather
//! than rejected on read. GUI metadata and parameters are saved snapshots, not
//! loaded from the referenced source.
//!
//! ## Interface components
//!
//! Component contents additionally require an `interface_components` array,
//! including when empty. Each entry has a plain-string component `id`, a `port`
//! referencing a port in the containing component's `ports`, a
//! signed 32-bit `position` object (`x` and `y`), and an unsigned 16-bit `rotation`
//! rounded and written like instance rotations. IDs must be unique across both
//! `components` and `interface_components`, and each exposed port may be
//! referenced by at most one interface component. An interface component exposes one
//! internal connection point using its `port` identifier. Its connection role
//! and node domain come from the referenced port definition; neither is saved separately.
//! For example, `{"id":"inlet","port":"flow","position":{"x":0,"y":20},"rotation":0}`
//! can be connected with `source_component: "inlet"` and `source_port: "flow"`
//! (or the corresponding `destination_` fields). Interface placement affects only the file
//! hash. Wiring also affects the external interface hash when it changes derived
//! connection requirements. Models have no interface components.
//! Interface-to-instance connections require the same role, causality, and domain.
//! Component files cannot declare multi ports (`power-c-multi`, `power-q-multi`,
//! `input-multi`, `petri-net-c-multi`, or `petri-net-q-multi`), because each
//! connection to a multiport gets its own subport and fixed internal wiring
//! cannot provide one per outside connection; such ports are reported by
//! validation. An exposed single port may instead attach to a nested multiport
//! of the same role, causality, and domain (`power-c` to `power-c-multi`,
//! `power-q` to `power-q-multi`, `input` to `input-multi`, `petri-net-c` to
//! `petri-net-c-multi`, or `petri-net-q` to `petri-net-q-multi`), using one
//! subport, and stays a single port from outside. Otherwise the types must be
//! exactly equal.
//!
//! ## GUI metadata and ports
//!
//! Component contents also require a `gui_metadata` object with `dimensions`
//! (`width` and `height` as unsigned 16-bit integers) and a tagged `icon` object.
//! Icons are `{"type":"file","path":"icon.svg"}` or `{"type":"builtin"}`.
//! Built-in icons use the instance's source key to look up the registry image;
//! unavailable definitions render as an unknown icon. No SVG data is saved.
//! Built-in icons are valid only on instances with built-in sources; a component
//! file's own icon, or an instance with a file-backed source, must use a file
//! icon. Such built-in icons are retained on read and rejected by validation and writes.
//! The previous plain-string icon representation is rejected.
//! Component and saved component instance dimensions must be at least 10x10
//! drawing units; smaller dimensions are retained on read and rejected by
//! validation and writes.
//! Icon paths are stored unchanged, without opening or resolving them. A file
//! icon path must be a file name directly within a project's `data/icons/`
//! directory. A component file's own icon and the icons of instances with
//! `file` or `builtin` sources refer to the project containing the saved file.
//! Instances with `external_file` sources copy their child's icon, which refers
//! to the source package's `data/icons/`, just as their `path` refers to that
//! package's `components/`. File icon names use a 1-64 character stem starting
//! with `a-z` and continuing with `a-z`, `0-9`, or `_`, followed by `.svg` or
//! `.png`, and not a Windows reserved device name. Invalid icon paths are retained on read and rejected by
//! validation and writes.
//! Shared GUI metadata has no position or rotation: component definitions are
//! unrotated, while instances own their placement and rotation. The previous
//! `gui_metadata.rotation` field is rejected rather than migrated or defaulted.
//!
//! Component definitions and saved instances require a `ports` array alongside
//! `gui_metadata`, including when empty. Port IDs must be unique within each
//! definition or snapshot. Each port has a plain-string `id` validated as a
//! [`hrafnix_keys::PortKey`], a required plain-string `display_name`, a role `type`, a node
//! domain `kind`, and a required `gui_metadata` object containing a `location`
//! object with unsigned 16-bit `x` and `y` drawing coordinates. Readers and writers
//! cap `x` to the containing component's declared icon width and `y` to its height.
//! For example, `{"id":"flow","display_name":"Flow","type":"power-c","kind":"hydraulic","required":false,"gui_metadata":{"location":{"x":0,"y":20}}}`.
//! Port display names are free-form strings without identifier validation.
//! Connections and uniqueness checks continue to use IDs, not display names.
//! Port names contribute to snapshot hashes and, for exposed component ports,
//! the component's external interface hash.
//! Every port also requires a boolean `required` field, independent of whether
//! its type has been declared. Known built-in instances replace their saved ports
//! (IDs, display names, types, locations, and `required` flags) and dimensions
//! with their registry definition's, using the built-in icon, and
//! discard saved `required_port_groups` because built-in definitions have none.
//! Discarded ports and groups must still have the documented JSON shape, but their
//! identifiers and type/kind combinations are not validated.
//! Registry port locations always fit the registry icon dimensions.
//! Unknown built-ins retain their saved snapshot. File-backed snapshots copy the
//! child's effective flags and `required_port_groups()`; readers never open child
//! files to obtain requirements.
//! Component files derive alternative groups from their saved child requirements
//! and valid internal connections before computing hashes. Each exposed port's
//! `required` flag is derived from whether it belongs to a derived group; saved
//! component port flags are replaced on read, never preserved.
//! A compatible ordinary internal port on another instance can satisfy a
//! requirement; loopback wiring between ports of the same instance cannot, and
//! passive `power-read` observer ports cannot satisfy required power ports. An interface
//! alone defers it to the parent. Multiple exposed aliases form one alternative
//! group, so connecting any one is sufficient. Only exposed ports that could be
//! wired directly to the requiring port (the same type, or a single port for a
//! nested multiport) inherit a child's requirement; a requirement reaching only
//! other exposed ports is reported with a dedicated diagnostic naming those ports.
//! Exposed multiports, already invalid on component files, never inherit
//! requirements.
//! Virtual alias links do not count as actual connections, and invalid wires
//! cannot satisfy requirements.
//! Multiport attachments are traced separately: physical networks are not joined
//! through the multiport. Its own requirement may be satisfied or inherited
//! through any of its attachment networks.
//! Explicit validation reports unsatisfied requirements, while reads and writes
//! accept them so incompletely wired documents can be saved while editing.
//! Invalid groups still block writes. Unknown port types remain editing
//! placeholders, not an unknown-requiredness state.
//! Derivation permits at most 1,000,000 total candidate port entries before
//! redundant groups are removed. Reads return a localized error before expanding
//! aliases beyond this fixed limit; the saved group format is unchanged.
//! Concrete roles are `input`, `output`, `power-c`, `power-q`,
//! `bidirectional-signal`, `power-c-multi`, `power-q-multi`, `power-read`,
//! `input-multi`, `petri-net-c`, `petri-net-q`, `petri-net-c-multi`, and
//! `petri-net-q-multi`.
//! Signal roles (`input`, `output`,
//! `bidirectional-signal`, and `input-multi`) accept only `signal`, `signal_nd`,
//! `signal_2d`, and `signal_3d`. Power roles (`power-c`, `power-q`,
//! `power-c-multi`, `power-q-multi`, and `power-read`) accept
//! only `hydraulic`, `hydraulic_temperature`, `pneumatic`,
//! `translational_mechanical`, `rotational_mechanical`, `electric`,
//! and `planar_mechanical`. Petri-net roles (`petri-net-c`, `petri-net-q`,
//! `petri-net-c-multi`, and `petri-net-q-multi`)
//! accept only `petri_net`, representing discrete state and token flow rather
//! than physical power. Component boundaries use these same concrete types;
//! `system`, `empty`, and `modelica` are not supported.
//! Unqualified `power`, `power-multi`, `petri-net`, and `petri-net-multi` roles
//! are rejected; use the causality-qualified `-c`/`-q` roles or `power-read`.
//! In memory, [`hrafnix_domain::port::PortType`] carries its supported domain;
//! ports do not store a separate, freely interchangeable kind.
//! [`hrafnix_domain::port::PortType::Unknown`] is a temporary placeholder.
//! Readers retain `{"type":"unknown","kind":"unknown"}` so it can be repaired;
//! validation and writing reject any unknown port in definitions or instance
//! snapshots.
//! No concrete role accepts `kind: "unknown"`, and the `unknown` role accepts
//! no concrete domain.
//! Readers reject incompatible `type`/`kind` pairs with a localized diagnostic.
//! Signal direction is expressed by `type`, not `kind`; `signal_input` and
//! `signal_output` are not domains. Missing `kind` fields are rejected, with
//! no inferred default or migration from role-only ports.
//! Port definitions live in [`crate::data::port`], independently of component drawing
//! metadata. Port identities, roles, domains, and drawing metadata contribute to interface hashes.
//! The previous `gui_metadata.ports` and direct port `location` fields are rejected.
//!
//! ## Translations
//!
//! Model and component contents require a `translations` object with a source
//! `language` string and a `translations` object mapping original text to target
//! language codes and translated strings. Both fields are required, even for an
//! empty translation table. Duplicate keys and language codes are rejected.
//!
//! ## Definitions and global settings
//!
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
//!
//! # Validation
//!
//! Component and model readers return the loaded data without running semantic
//! or canvas validation. Call [`crate::data::component::ComponentFile::validate`] or
//! [`crate::data::model::ModelFile::validate`] explicitly to collect validation errors
//! (duplicate document object or port IDs, unknown port types, undersized component
//! dimensions below 10x10, invalid component source
//! file names, unknown or duplicate interface port references, connections to
//! unknown components or ports, self-connections, duplicate connections except
//! when either endpoint is `input-multi`, incompatible connection types, or overlapping
//! foreground decorations, components, interface components, and connection
//! midpoints) so callers can surface them for
//! repair. Writing rejects files while those errors remain.
//! Connection compatibility uses [`hrafnix_domain::connections::can_connect`]
//! for instance-to-instance and interface-to-interface links, and
//! [`hrafnix_domain::connections::interface_matches`] for interface-to-instance
//! links. These are order-independent pairwise checks; driver/peer counts and
//! other graph-wide rules are not checked.
//! Overlaps are aggregated into one error per file with the total overlapping-pair
//! count in [`hrafnix_message::message::Message::occurrence_count`] and the first pair
//! in canvas iteration order as translation parameters. Counting indexes both
//! drawing axes without enumerating every overlapping pair.

/// Component file reading and writing.
pub mod component;
/// Model file reading and writing.
pub mod model;
/// Project Monte Carlo specification reading and writing.
pub mod monte_carlo;
/// Project TOML manifest reading and writing.
pub mod project;
/// Project test specification reading and writing.
pub mod test;

#[cfg(test)]
mod tests {
    use super::component::write_component_file;
    use super::model::write_model_file;
    use crate::data::component::ComponentFile;
    use crate::data::component_instance::ComponentInstance;
    use crate::data::interface_component::InterfaceComponent;
    use crate::data::metadata_general::MetadataFile;
    use crate::data::model::ModelFile;
    use crate::data::port::Port;
    use crate::data::translations::TranslationsFile;
    use camino::Utf8PathBuf;
    use hrafnix_datastore::definition::{
        ConstraintObjectDefinition, GlobalObjectDefinition, ParameterObjectDefinition,
        VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen};
    use hrafnix_domain::constant::PortGuiMetadata;
    use hrafnix_domain::constant::metadata_gui::GuiMetadata;
    use hrafnix_domain::constant::port_location::PortLocation;
    use hrafnix_domain::constant::{dimension::Dimension, position::Position, rotation::Rotation};
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_domain::project::{PackageVersion, ProjectPackage};
    use hrafnix_domain::source::ComponentSource;
    use hrafnix_keys::{component_key, port_key, project_key};
    use hrafnix_message::message::{MessageCategory, MessageLevel};
    use std::collections::BTreeMap;
    use std::fs;
    use std::io::ErrorKind;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Owns only the directory and document created by the preflight test.
    #[derive(Debug)]
    struct PreflightDirectory {
        /// Unique absolute directory in the system temporary directory.
        path: Utf8PathBuf,
        /// File stem created inside the directory, with the extension of its subdirectory.
        stem: &'static str,
    }

    impl PreflightDirectory {
        /// Creates a unique absolute directory without replacing an existing path.
        fn new(stem: &'static str) -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let temp_dir = Utf8PathBuf::try_from(std::env::temp_dir()).unwrap();
            loop {
                let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
                let path = temp_dir.join(format!(
                    "hrafnix-files-preflight-test-{}-{id}",
                    std::process::id()
                ));
                match fs::create_dir(&path) {
                    Ok(()) => {
                        fs::create_dir(path.join("models")).unwrap();
                        fs::create_dir(path.join("components")).unwrap();
                        return Self { path, stem };
                    }
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("Failed to create test directory '{path}': {error}"),
                }
            }
        }

        /// Returns the name of the document owned by this test directory inside `subdir`.
        fn file_name(&self, subdir: &str) -> Utf8PathBuf {
            let extension = if subdir == "models" { "hxm" } else { "hxc" };
            Utf8PathBuf::from(format!("{}.{extension}", self.stem))
        }

        /// Returns the path to the document owned by this test directory inside `subdir`.
        fn file_path(&self, subdir: &str) -> Utf8PathBuf {
            self.path.join(subdir).join(self.file_name(subdir))
        }

        /// Returns a local source matching this directory's component destination.
        fn component_source(&self) -> ComponentSource {
            ComponentSource::File {
                path: self.file_name("components").as_str().into(),
            }
        }
    }

    impl Drop for PreflightDirectory {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.path));
        }
    }

    #[test]
    fn writing_duplicate_instance_ids_preserves_the_existing_document() {
        let directory = PreflightDirectory::new("duplicate_ids");
        let original = b"{\"existing\":\"document\"}\n";
        for root in ["model", "component"] {
            let subdir = if root == "model" {
                "models"
            } else {
                "components"
            };
            let path = directory.file_path(subdir);
            fs::write(&path, original).unwrap();
            let metadata =
                MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0));
            let source = ComponentSource::Builtin {
                key: hrafnix_keys::builtin_component_key!("builtin", "clock", 1).into(),
            };
            let gui_metadata = GuiMetadata::new(
                Dimension::new(10, 10),
                hrafnix_domain::Icon::File("icon.svg".into()),
            );
            // Construct this invalid snapshot directly to exercise write preflight validation.
            let instance = ComponentInstance::new(
                component_key!("temperature_sensor").into(),
                source.clone(),
                MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0)),
                Position::new(0, 0),
                Rotation::Degrees0,
                gui_metadata.clone(),
                Vec::new(),
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
                Vec::new(),
            );
            let duplicate = ComponentInstance::new(
                component_key!("temperature_sensor").into(),
                source,
                MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0)),
                Position::new(10, 0),
                Rotation::Degrees0,
                gui_metadata.clone(),
                Vec::new(),
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
                Vec::new(),
            );
            let instances = vec![instance, duplicate];
            let translations = TranslationsFile::new("en".into(), BTreeMap::new());
            let errors = if root == "model" {
                write_model_file(
                    &ModelFile::new(
                        metadata,
                        Vec::new(),
                        Vec::new(),
                        &GlobalObjectFrozen::new(GlobalObjectDefinition::default()),
                        instances,
                        Vec::new(),
                        translations,
                        ParameterObjectDefinition::default(),
                        VariableObjectDefinition::default(),
                        ConstraintObjectDefinition::default(),
                    ),
                    &directory.path,
                    &directory.file_name(subdir),
                )
            } else {
                write_component_file(
                    &ComponentFile::new(
                        metadata,
                        directory.component_source(),
                        gui_metadata,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        instances,
                        Vec::new(),
                        Vec::new(),
                        translations,
                        ParameterObjectDefinition::default(),
                        VariableObjectDefinition::default(),
                        ConstraintObjectDefinition::default(),
                    )
                    .unwrap(),
                    &directory.path,
                    &directory.file_name(subdir),
                )
            }
            .unwrap_err();
            assert_eq!(errors.len(), 1);
            let error = errors.first().unwrap();

            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_duplicate_component_id"
            );
            assert_eq!(error.translate_data().message_params().len(), 1);
            assert_eq!(
                error.translate_data().message_params()["key"].as_str(),
                "temperature_sensor"
            );
            assert!(error.extra_detail().is_none());
            assert_eq!(fs::read(&path).unwrap(), original);
            let entries: Vec<_> = fs::read_dir(directory.path.join(subdir))
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert_eq!(entries, [directory.file_name(subdir).as_str()]);
        }
    }

    #[test]
    fn writing_duplicate_port_ids_preserves_the_existing_document() {
        let port = Port::new(
            port_key!("flow").into(),
            "Flow".into(),
            PortType::Input(SignalKind::Scalar),
            PortGuiMetadata::new(PortLocation::new(0, 0)),
            false,
        );
        assert_invalid_ports_preserve_the_existing_document(
            &[port.clone(), port],
            "files_duplicate_port_id",
        );
    }

    #[test]
    fn writing_unknown_port_types_preserves_the_existing_document() {
        let port = Port::new(
            port_key!("flow").into(),
            "Flow".into(),
            PortType::Unknown,
            PortGuiMetadata::new(PortLocation::new(0, 0)),
            false,
        );
        assert_invalid_ports_preserve_the_existing_document(&[port], "files_unknown_port_type");
    }

    /// Checks validation failures leave both the destination and directory unchanged.
    fn assert_invalid_ports_preserve_the_existing_document(ports: &[Port], message_key: &str) {
        let directory = PreflightDirectory::new("invalid_ports");
        let original = b"{\"existing\":\"document\"}\n";
        for target in [
            "component",
            "component-snapshot",
            "component-and-snapshot",
            "model-snapshot",
        ] {
            let expected_objects: &[&str] = match target {
                "component" => &["flow"],
                "component-and-snapshot" => &["flow", "example"],
                _ => &["example"],
            };
            let subdir = if target == "model-snapshot" {
                "models"
            } else {
                "components"
            };
            let path = directory.file_path(subdir);
            fs::write(&path, original).unwrap();
            let ports = ports.to_vec();
            let metadata =
                MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0));
            let source = ComponentSource::Builtin {
                key: hrafnix_keys::builtin_component_key!("builtin", "example", 1).into(),
            };
            let gui_metadata = GuiMetadata::new(
                Dimension::new(10, 10),
                hrafnix_domain::Icon::File("icon.svg".into()),
            );
            let instance = ComponentInstance::new(
                component_key!("example").into(),
                source,
                MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0)),
                Position::new(0, 0),
                Rotation::Degrees0,
                gui_metadata.clone(),
                if target == "component" {
                    Vec::new()
                } else {
                    ports.clone()
                },
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
                Vec::new(),
            );
            let translations = TranslationsFile::new("en".into(), BTreeMap::new());
            let (validation_errors, write_errors) = if target == "model-snapshot" {
                let model = ModelFile::new(
                    metadata,
                    Vec::new(),
                    Vec::new(),
                    &GlobalObjectFrozen::new(GlobalObjectDefinition::default()),
                    vec![instance],
                    Vec::new(),
                    translations,
                    ParameterObjectDefinition::default(),
                    VariableObjectDefinition::default(),
                    ConstraintObjectDefinition::default(),
                );
                (
                    model.validate().unwrap_err(),
                    write_model_file(&model, &directory.path, &directory.file_name(subdir))
                        .unwrap_err(),
                )
            } else {
                let component = ComponentFile::new(
                    metadata,
                    directory.component_source(),
                    gui_metadata,
                    if matches!(target, "component" | "component-and-snapshot") {
                        ports
                    } else {
                        Vec::new()
                    },
                    Vec::new(),
                    Vec::new(),
                    vec![instance],
                    Vec::new(),
                    Vec::new(),
                    translations,
                    ParameterObjectDefinition::default(),
                    VariableObjectDefinition::default(),
                    ConstraintObjectDefinition::default(),
                )
                .unwrap();
                (
                    component.validate().unwrap_err(),
                    write_component_file(&component, &directory.path, &directory.file_name(subdir))
                        .unwrap_err(),
                )
            };
            assert_eq!(
                validation_errors.with_file_path(&hrafnix_message::path::Path::new(path.as_str())),
                write_errors
            );
            assert_eq!(write_errors.len(), expected_objects.len());
            for (error, expected_object) in write_errors.iter().zip(expected_objects) {
                assert_eq!(error.occurrence_count(), 1);
                assert_eq!(
                    error.object_path().unwrap().object_key().as_str(),
                    *expected_object
                );
                assert_eq!(error.level(), MessageLevel::Error);
                assert_eq!(error.category(), MessageCategory::File);
                assert_eq!(error.translate_data().message_key().as_str(), message_key);
                assert_eq!(error.translate_data().message_params()["key"], "flow");
            }
            assert_eq!(fs::read(&path).unwrap(), original);
            assert_eq!(
                fs::read_dir(directory.path.join(subdir)).unwrap().count(),
                1
            );
        }
    }

    #[test]
    fn writing_invalid_interface_components_preserves_the_existing_document() {
        let directory = PreflightDirectory::new("invalid_interfaces");
        let path = directory.file_path("components");
        let original = b"{\"existing\":\"document\"}\n";
        let port = Port::new(
            port_key!("flow").into(),
            "Flow".into(),
            PortType::Input(SignalKind::Scalar),
            PortGuiMetadata::new(PortLocation::new(0, 0)),
            false,
        );
        let source = ComponentSource::Builtin {
            key: hrafnix_keys::builtin_component_key!("builtin", "example", 1).into(),
        };
        let gui_metadata = GuiMetadata::new(
            Dimension::new(10, 10),
            hrafnix_domain::Icon::File("icon.svg".into()),
        );
        let instance = ComponentInstance::new(
            component_key!("heater").into(),
            source,
            MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0)),
            Position::new(100, 0),
            Rotation::Degrees0,
            gui_metadata.clone(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
            Vec::new(),
        );
        let cases = [
            (
                vec![InterfaceComponent::new(
                    component_key!("heater").into(),
                    port_key!("flow").into(),
                    Position::new(0, 0),
                    Rotation::Degrees0,
                )],
                "files_duplicate_component_id",
                "heater",
            ),
            (
                vec![InterfaceComponent::new(
                    component_key!("inlet").into(),
                    port_key!("missing").into(),
                    Position::new(0, 0),
                    Rotation::Degrees0,
                )],
                "files_interface_component_unknown_port",
                "missing",
            ),
            (
                vec![
                    InterfaceComponent::new(
                        component_key!("inlet").into(),
                        port_key!("flow").into(),
                        Position::new(0, 0),
                        Rotation::Degrees0,
                    ),
                    InterfaceComponent::new(
                        component_key!("inlet_two").into(),
                        port_key!("flow").into(),
                        Position::new(10, 0),
                        Rotation::Degrees0,
                    ),
                ],
                "files_duplicate_interface_component_port",
                "flow",
            ),
        ];
        for (interfaces, expected_key, expected_param) in cases {
            fs::write(&path, original).unwrap();
            let errors = write_component_file(
                &ComponentFile::new(
                    MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0)),
                    directory.component_source(),
                    gui_metadata.clone(),
                    vec![port.clone()],
                    Vec::new(),
                    Vec::new(),
                    vec![instance.clone()],
                    interfaces,
                    Vec::new(),
                    TranslationsFile::new("en".into(), BTreeMap::new()),
                    ParameterObjectDefinition::default(),
                    VariableObjectDefinition::default(),
                    ConstraintObjectDefinition::default(),
                )
                .unwrap(),
                &directory.path,
                &directory.file_name("components"),
            )
            .unwrap_err();
            assert_eq!(errors.len(), 1);
            let error = errors.first().unwrap();
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(error.translate_data().message_key().as_str(), expected_key);
            assert_eq!(
                error.translate_data().message_params()["key"],
                expected_param
            );
            assert_eq!(fs::read(&path).unwrap(), original);
            assert_eq!(
                fs::read_dir(directory.path.join("components"))
                    .unwrap()
                    .count(),
                1
            );
        }
    }

    /// Returns an empty, valid component with the given source.
    fn empty_component(source: ComponentSource) -> ComponentFile {
        ComponentFile::new(
            MetadataFile::new("".into(), "".into(), "".into(), MinimumVersion::new(0, 0)),
            source,
            GuiMetadata::new(
                Dimension::new(10, 10),
                hrafnix_domain::Icon::File("icon.svg".into()),
            ),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        )
        .unwrap()
    }

    #[test]
    fn writing_mismatched_component_sources_preserves_the_existing_document() {
        let directory = PreflightDirectory::new("saved");
        let path = directory.file_path("components");
        let original = b"{\"existing\":\"document\"}\n";
        let package = ProjectPackage::new(
            project_key!("@example/components").into(),
            PackageVersion::from_parts(1, 2, 3),
        );
        let other_path = hrafnix_shareable_string::ShareableString::from("other.hxc");
        let sources = [
            ComponentSource::Builtin {
                key: hrafnix_keys::builtin_component_key!("builtin", "example", 1).into(),
            },
            ComponentSource::File {
                path: other_path.clone(),
            },
            ComponentSource::File {
                path: "components/saved.hxc".into(),
            },
            ComponentSource::ExternalFile {
                package: package.clone(),
                path: other_path,
            },
            ComponentSource::ExternalFile {
                package,
                path: "saved.hxc".into(),
            },
        ];
        for source in sources {
            fs::write(&path, original).unwrap();
            let errors = write_component_file(
                &empty_component(source),
                &directory.path,
                &directory.file_name("components"),
            )
            .unwrap_err();
            assert_eq!(errors.len(), 1);
            let error = errors.first().unwrap();
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_component_source_mismatch"
            );
            let params = error.translate_data().message_params();
            assert_eq!(params["path"], path.as_str());
            assert_eq!(params["expected"], "saved.hxc");
            assert_eq!(fs::read(&path).unwrap(), original);
            assert_eq!(
                fs::read_dir(directory.path.join("components"))
                    .unwrap()
                    .count(),
                1
            );
        }

        write_component_file(
            &empty_component(directory.component_source()),
            &directory.path,
            &directory.file_name("components"),
        )
        .unwrap();
        assert_ne!(fs::read(&path).unwrap(), original);
    }

    #[test]
    fn writing_a_component_to_an_invalid_path_reports_localized_io_error() {
        let directory = PreflightDirectory::new("invalid");
        let errors = write_component_file(
            &empty_component(directory.component_source()),
            &directory.path.join("invalid\0root"),
            &directory.file_name("components"),
        )
        .unwrap_err();
        assert_eq!(errors.len(), 1);
        let error = errors.first().unwrap();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_io_invalid_input"
        );
        assert!(error.extra_detail().is_some());
    }
}
