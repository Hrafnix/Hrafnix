use crate::common::hash::{instance_hash, interface_hash};
use crate::data::metadata_general::MetadataFile;
use crate::data::port::Port;
pub use crate::data::project::ProjectPackage;
use crate::scheme::writer::FORMAT_MINIMUM_VERSION;
use hrafnix_built_in_registry::registry;
use hrafnix_common::minimum_version::MinimumVersion;
pub use hrafnix_common::project::PackageVersion;
pub use hrafnix_common::source::ComponentSource;
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_gui_common::Icon;
use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
use hrafnix_gui_common::constant::position::Position;
use hrafnix_gui_common::constant::rotation::Rotation;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// A saved instance of a file-defined or built-in component.
#[derive(Debug, Clone)]
pub struct ComponentInstance {
    /// Identifier unique within the containing model or component.
    id: ComponentKey,
    /// Saved child metadata, or a known built-in definition's exact metadata.
    metadata: MetadataFile,
    /// Unresolved reference to the instance's component definition.
    source: ComponentSource,
    /// Position in the containing drawing.
    position: Position,
    /// Clockwise rotation of the instance's icon and ports about the center of their bounds.
    rotation: Rotation,
    /// Saved dimensions and icon.
    gui_metadata: GuiMetadata,
    /// Saved functional ports and their drawing metadata.
    ports: Vec<Port>,
    /// Alternative required ports: connecting any member satisfies the group's requirement.
    required_port_groups: Vec<Vec<PortKey>>,
    /// Ordered parameter definitions and current unevaluated expressions.
    parameters: ParameterObjectFrozen,
    /// BLAKE3 hash of the external interface shared with the child component.
    interface_hash: [u8; 32],
    /// BLAKE3 hash of the interface, source, and rotation.
    instance_hash: [u8; 32],
}

impl ComponentInstance {
    /// Creates a new component instance and computes its interface and instance hashes.
    ///
    /// Known built-in sources are rebuilt from their registry definition, replacing
    /// saved metadata, GUI metadata, ports, and parameter definitions. Built-in metadata
    /// uses the definition's display name, description, and minimum version with an
    /// empty author, and the icon is always [`Icon::Builtin`]. Saved parameter values
    /// are merged into a frozen object built from the registry's parameter definitions
    /// (see [`ParameterObjectFrozen::merge_from`]); values for removed or incompatible
    /// parameters are dropped. Saved alternative groups are discarded because built-in
    /// definitions have none. Unknown built-ins and file-backed sources keep their snapshot.
    /// Saved groups and their members are sorted so equivalent snapshots share hashes;
    /// duplicates are kept for validation to report.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        id: ComponentKey,
        source: ComponentSource,
        mut metadata: MetadataFile,
        position: Position,
        rotation: Rotation,
        mut gui_metadata: GuiMetadata,
        mut ports: Vec<Port>,
        mut parameters: ParameterObjectFrozen,
        mut required_port_groups: Vec<Vec<PortKey>>,
    ) -> Self {
        if let ComponentSource::Builtin { key } = &source
            && let Some(definition) = registry::get(key)
        {
            metadata = MetadataFile::new(
                definition.display_name().into(),
                definition.description().into(),
                ShareableString::default(),
                definition.minimum_version(),
            );
            gui_metadata = GuiMetadata::new(definition.icon().dimensions(), Icon::Builtin);
            ports = definition
                .ports()
                .iter()
                .map(|defined| {
                    Port::new(
                        defined.id().into(),
                        defined.display_name().into(),
                        defined.port_type(),
                        defined.gui_metadata(),
                        defined.required(),
                    )
                })
                .collect();
            let mut rebuilt = ParameterObjectFrozen::new(definition.parameters().into_definition());
            rebuilt.merge_from(&parameters);
            parameters = rebuilt;
            required_port_groups.clear();
        }
        // Match the sorted order of derived component groups so equal snapshots hash equally.
        for group in &mut required_port_groups {
            group.sort_unstable();
        }
        required_port_groups.sort_unstable();
        let interface_hash = interface_hash(
            &metadata,
            &gui_metadata,
            &ports,
            parameters.definition(),
            &required_port_groups,
        );
        let instance_hash = instance_hash(interface_hash, &source, rotation);
        Self {
            id,
            metadata,
            source,
            position,
            rotation,
            gui_metadata,
            ports,
            required_port_groups,
            parameters,
            interface_hash,
            instance_hash,
        }
    }

    /// Returns the identifier unique within the containing model or component.
    #[must_use]
    pub const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the unresolved reference to the instance's component definition.
    #[must_use]
    pub const fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns the saved metadata of the child definition, including its minimum
    /// Hrafnix version requirement.
    ///
    /// Known built-ins use their registry definition's exact metadata.
    /// File-backed and unknown built-in sources retain their supplied snapshot
    /// without resolving external files.
    #[must_use]
    pub const fn metadata(&self) -> &MetadataFile {
        &self.metadata
    }

    /// Returns the position in the containing drawing.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the clockwise rotation about the center of the instance's icon bounds.
    #[must_use]
    pub const fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Returns the saved dimensions and icon.
    ///
    /// Known built-ins use their registry icon's dimensions with [`Icon::Builtin`].
    #[must_use]
    pub const fn gui_metadata(&self) -> &GuiMetadata {
        &self.gui_metadata
    }

    /// Returns the saved functional ports and their drawing metadata.
    ///
    /// Known built-ins use their registry definition's ports exactly, in definition order.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// Returns alternative required-port groups saved from the child definition.
    ///
    /// Required ports absent from these groups must be connected individually.
    /// Always empty for known built-ins.
    #[must_use]
    pub fn required_port_groups(&self) -> &[Vec<PortKey>] {
        &self.required_port_groups
    }

    /// Returns the ordered parameter definitions and current unevaluated expressions.
    ///
    /// Known built-ins use their registry definition's parameter definitions, with
    /// compatible saved values merged in.
    #[must_use]
    pub const fn parameters(&self) -> &ParameterObjectFrozen {
        &self.parameters
    }

    /// Returns the BLAKE3 hash of the external interface: child metadata, GUI
    /// metadata, ports, parameter definitions, and required-port groups.
    ///
    /// Equals the child [`ComponentFile::interface_hash`](crate::data::component::ComponentFile::interface_hash)
    /// when this snapshot matches it, so a mismatch indicates a stale snapshot.
    #[must_use]
    pub const fn interface_hash(&self) -> [u8; 32] {
        self.interface_hash
    }

    /// Returns the BLAKE3 hash of [`Self::interface_hash`] combined with the
    /// instance's source and rotation.
    ///
    /// Excludes the identifier, position, and current parameter values.
    #[must_use]
    pub const fn instance_hash(&self) -> [u8; 32] {
        self.instance_hash
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.source.launder(store);
        self.metadata.launder(store);
        for port in &mut self.ports {
            port.launder(store);
        }
        for group in &mut self.required_port_groups {
            for key in group {
                key.launder(store);
            }
        }
        self.parameters.launder(store);
    }
}

impl PartialEq for ComponentInstance {
    fn eq(&self, other: &Self) -> bool {
        self.instance_hash == other.instance_hash
            && self.id == other.id
            && self.source == other.source
            && self.metadata == other.metadata
            && self.position == other.position
            && self.rotation == other.rotation
            && self.gui_metadata == other.gui_metadata
            && self.ports == other.ports
            && self.required_port_groups == other.required_port_groups
            && self.parameters == other.parameters
    }
}

/// Returns the lowest Hrafnix version able to open a file in the current format
/// containing `components`: the format's requirement, raised only by saved children.
pub(crate) fn lowest_minimum_version(components: &[ComponentInstance]) -> MinimumVersion {
    components
        .iter()
        .map(|component| component.metadata().minimum_version())
        .fold(FORMAT_MINIMUM_VERSION, Ord::max)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{ComponentInstance, lowest_minimum_version};
    use crate::data::metadata_general::MetadataFile;
    use crate::scheme::writer::FORMAT_MINIMUM_VERSION;
    use hrafnix_common::minimum_version::MinimumVersion;
    use hrafnix_common::source::ComponentSource;
    use hrafnix_datastore::definition::ParameterObjectDefinition;
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_gui_common::Icon;
    use hrafnix_gui_common::constant::{
        dimension::Dimension, metadata_gui::GuiMetadata, position::Position, rotation::Rotation,
    };
    use hrafnix_keys::component_key;

    /// A file-backed instance whose snapshot requires `version`.
    pub(crate) fn instance_requiring(version: MinimumVersion) -> ComponentInstance {
        ComponentInstance::new(
            component_key!("child").into(),
            ComponentSource::File {
                path: "child.hxc".into(),
            },
            MetadataFile::new("Child".into(), "".into(), "".into(), version),
            Position::new(0, 0),
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
            Vec::new(),
        )
    }

    #[test]
    fn lowest_version_is_the_format_requirement_raised_only_by_children() {
        assert_eq!(lowest_minimum_version(&[]), FORMAT_MINIMUM_VERSION);
        for (children, expected) in [
            (vec![MinimumVersion::new(0, 0)], FORMAT_MINIMUM_VERSION),
            (
                vec![MinimumVersion::new(1, u16::MAX), MinimumVersion::new(2, 0)],
                MinimumVersion::new(2, 0),
            ),
            (
                vec![MinimumVersion::new(2, 1), MinimumVersion::new(0, 0)],
                MinimumVersion::new(2, 1),
            ),
        ] {
            let instances: Vec<_> = children.into_iter().map(instance_requiring).collect();
            assert_eq!(lowest_minimum_version(&instances), expected);
        }
    }

    #[test]
    fn both_version_parts_contribute_to_interface_hashes() {
        let base = instance_requiring(MinimumVersion::new(0, 0)).interface_hash();
        for version in [MinimumVersion::new(1, 0), MinimumVersion::new(0, 1)] {
            assert_ne!(
                instance_requiring(version).interface_hash(),
                base,
                "{version}"
            );
        }
    }
}
