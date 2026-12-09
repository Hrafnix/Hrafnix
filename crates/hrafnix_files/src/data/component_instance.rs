use crate::common::hash::instance_interface_hash;
use crate::data::port::Port;
pub use crate::data::project::ProjectPackage;
use crate::scheme::writer::FORMAT_MINIMUM_VERSION;
use hrafnix_built_in_registry::registry;
use hrafnix_common::minimum_version::MinimumVersion;
pub use hrafnix_common::project::PackageVersion;
pub use hrafnix_common::source::ComponentSource;
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
use hrafnix_gui_common::constant::position::Position;
use hrafnix_gui_common::constant::rotation::Rotation;
use hrafnix_keys::ComponentKey;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// A saved instance of a file-defined or built-in component.
#[derive(Debug, Clone)]
pub struct ComponentInstance {
    /// Identifier unique within the containing model or component.
    id: ComponentKey,
    /// Saved name shown to users, independent of the instance identifier.
    display_name: ShareableString,
    /// Saved free-form description of this instance.
    description: ShareableString,
    /// Unresolved reference to the instance's component definition.
    source: ComponentSource,
    /// Saved child requirement, or a known built-in definition's exact requirement.
    minimum_version: MinimumVersion,
    /// Position in the containing drawing.
    position: Position,
    /// Clockwise rotation of the instance's icon and ports about the center of their bounds.
    rotation: Rotation,
    /// Saved dimensions and icon.
    gui_metadata: GuiMetadata,
    /// Saved functional ports and their drawing metadata.
    ports: Vec<Port>,
    /// Ordered parameter definitions and current unevaluated expressions.
    parameters: ParameterObjectFrozen,
    /// BLAKE3 hash of the saved interface metadata and parameter definitions.
    interface_hash: [u8; 32],
}

impl ComponentInstance {
    /// Creates a new component instance and computes its interface hash.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new<S1: Into<ShareableString>, S2: Into<ShareableString>>(
        id: ComponentKey,
        display_name: S1,
        description: S2,
        source: ComponentSource,
        minimum_version: MinimumVersion,
        position: Position,
        rotation: Rotation,
        gui_metadata: GuiMetadata,
        ports: Vec<Port>,
        parameters: ParameterObjectFrozen,
    ) -> Self {
        let display_name = display_name.into();
        let description = description.into();
        let mut minimum_version = minimum_version;
        if let ComponentSource::Builtin { key } = &source
            && let Some(definition) = registry::get(key)
        {
            minimum_version = definition.minimum_version();
        }
        let interface_hash = instance_interface_hash(
            display_name.as_str(),
            description.as_str(),
            &source,
            minimum_version,
            rotation,
            &gui_metadata,
            &ports,
            parameters.definition(),
        );
        Self {
            id,
            display_name,
            description,
            source,
            minimum_version,
            position,
            rotation,
            gui_metadata,
            ports,
            parameters,
            interface_hash,
        }
    }

    /// Returns the identifier unique within the containing model or component.
    #[must_use]
    pub const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the saved name shown to users.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns the saved free-form description of this instance.
    #[must_use]
    pub const fn description(&self) -> &ShareableString {
        &self.description
    }

    /// Returns the unresolved reference to the instance's component definition.
    #[must_use]
    pub const fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns the saved minimum Hrafnix version required by this child.
    ///
    /// Known built-ins use their registry definition's exact requirement.
    /// File-backed and unknown built-in sources retain their supplied snapshot
    /// requirement without resolving external files.
    #[must_use]
    pub const fn minimum_version(&self) -> MinimumVersion {
        self.minimum_version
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
    #[must_use]
    pub const fn gui_metadata(&self) -> &GuiMetadata {
        &self.gui_metadata
    }

    /// Returns the saved functional ports and their drawing metadata.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// Returns the ordered parameter definitions and current unevaluated expressions.
    #[must_use]
    pub const fn parameters(&self) -> &ParameterObjectFrozen {
        &self.parameters
    }

    /// Returns the BLAKE3 hash of the saved interface metadata and parameter definitions.
    #[must_use]
    pub const fn interface_hash(&self) -> [u8; 32] {
        self.interface_hash
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.display_name = store.launder(&self.display_name);
        self.description = store.launder(&self.description);
        self.source.launder(store);
        for port in &mut self.ports {
            port.launder(store);
        }
        self.parameters.launder(store);
    }
}

impl PartialEq for ComponentInstance {
    fn eq(&self, other: &Self) -> bool {
        self.interface_hash == other.interface_hash
            && self.id == other.id
            && self.display_name == other.display_name
            && self.description == other.description
            && self.source == other.source
            && self.minimum_version == other.minimum_version
            && self.position == other.position
            && self.rotation == other.rotation
            && self.gui_metadata == other.gui_metadata
            && self.ports == other.ports
            && self.parameters == other.parameters
    }
}

/// Returns the lowest Hrafnix version able to open a file in the current format
/// containing `components`: the format's requirement, raised only by saved children.
pub(crate) fn lowest_minimum_version(components: &[ComponentInstance]) -> MinimumVersion {
    components
        .iter()
        .map(ComponentInstance::minimum_version)
        .fold(FORMAT_MINIMUM_VERSION, Ord::max)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{ComponentInstance, lowest_minimum_version};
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
            "Child",
            "",
            ComponentSource::File {
                path: "child.hxc".into(),
            },
            version,
            Position::new(0, 0),
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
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
