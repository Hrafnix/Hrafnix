use crate::common::hash::{instance_hash, interface_hash};
use crate::data::component::ComponentFile;
use crate::data::metadata_general::MetadataFile;
use crate::data::port::Port;
pub use crate::data::project::ProjectPackage;
use crate::scheme::writer::FORMAT_MINIMUM_VERSION;
use hrafnix_built_in_registry::registry;
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_domain::Icon;
use hrafnix_domain::constant::metadata_gui::GuiMetadata;
use hrafnix_domain::constant::position::Position;
use hrafnix_domain::constant::rotation::Rotation;
use hrafnix_domain::minimum_version::MinimumVersion;
pub use hrafnix_domain::project::PackageVersion;
pub use hrafnix_domain::source::ComponentSource;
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
    /// Ordered variable definitions from the child component.
    variables: VariableObjectDefinition,
    /// Declarative constraint definitions from the child component.
    constraints: ConstraintObjectDefinition,
    /// BLAKE3 hash of the external interface shared with the child component.
    interface_hash: [u8; 32],
    /// BLAKE3 hash of the interface, source, and rotation.
    instance_hash: [u8; 32],
}

impl ComponentInstance {
    /// Creates a new component instance and computes its interface and instance hashes.
    ///
    /// Known built-in sources are rebuilt from their registry definition, replacing
    /// saved metadata, GUI metadata, ports, parameter definitions, variable definitions,
    /// and constraints. Built-in metadata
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
        mut variables: VariableObjectDefinition,
        mut constraints: ConstraintObjectDefinition,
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
            variables = definition.variables().into_definition();
            constraints = definition.constraint_definition().into_owned();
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
            &variables,
            &constraints,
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
            variables,
            constraints,
            interface_hash,
            instance_hash,
        }
    }

    /// Creates an instance whose snapshot copies `child`'s external interface:
    /// metadata, GUI metadata, ports (with their derived `required` flags),
    /// required-port groups, parameter definitions with default values,
    /// variable definitions, and declarative constraints.
    ///
    /// The resulting [`Self::interface_hash`] equals
    /// [`ComponentFile::interface_hash`]. The source is `child`'s
    /// [`ComponentFile::source`] provenance, so the instance references the file
    /// it was created from.
    #[must_use]
    pub fn from_component_file(
        id: ComponentKey,
        position: Position,
        rotation: Rotation,
        child: &ComponentFile,
    ) -> Self {
        Self::new(
            id,
            child.source().clone(),
            child.metadata().clone(),
            position,
            rotation,
            child.gui_metadata().clone(),
            child.ports().to_vec(),
            ParameterObjectFrozen::new(child.parameter_definition().clone()),
            child.variable_definition().clone(),
            child.constraint_definition().clone(),
            child.required_port_groups().to_vec(),
        )
    }

    /// Replaces this snapshot with `child`'s external interface, as
    /// [`Self::from_component_file`] does, keeping the identifier, source,
    /// position, and rotation.
    ///
    /// Like [`ParameterObjectFrozen::merge_from`], leaves this instance unchanged
    /// when `child` is not its definition: its [`ComponentFile::source`] must equal
    /// [`Self::source`].
    ///
    /// Current parameter values are merged into the child's parameter definitions
    /// (see [`ParameterObjectFrozen::merge_from`]); values for removed or
    /// incompatible parameters are dropped.
    pub fn merge_from_component_file(&mut self, child: &ComponentFile) {
        if self.source != *child.source() {
            return;
        }
        self.merge_snapshot(
            child.metadata(),
            child.gui_metadata(),
            child.ports(),
            child.parameter_definition(),
            child.variable_definition(),
            child.constraint_definition(),
            child.required_port_groups(),
        );
    }

    /// Replaces this snapshot with `other`'s metadata, GUI metadata, ports,
    /// required-port groups, parameter definitions, variable definitions, and
    /// constraints, keeping the identifier, source, position, and rotation.
    ///
    /// Like [`ParameterObjectFrozen::merge_from`], leaves this instance unchanged
    /// unless both instances have the same [`Self::source`].
    ///
    /// Current parameter values are merged into `other`'s parameter definitions
    /// (see [`ParameterObjectFrozen::merge_from`]); values for removed or
    /// incompatible parameters are dropped, and `other`'s values are ignored.
    pub fn merge_from_component_instance(&mut self, other: &Self) {
        if self.source != other.source {
            return;
        }
        self.merge_snapshot(
            &other.metadata,
            &other.gui_metadata,
            &other.ports,
            other.parameters.definition(),
            &other.variables,
            &other.constraints,
            &other.required_port_groups,
        );
    }

    /// Rebuilds this instance from a new snapshot, merging current parameter values.
    #[allow(clippy::too_many_arguments)]
    fn merge_snapshot(
        &mut self,
        metadata: &MetadataFile,
        gui_metadata: &GuiMetadata,
        ports: &[Port],
        parameter_definition: &ParameterObjectDefinition,
        variable_definition: &VariableObjectDefinition,
        constraint_definition: &ConstraintObjectDefinition,
        required_port_groups: &[Vec<PortKey>],
    ) {
        let mut parameters = ParameterObjectFrozen::new(parameter_definition.clone());
        parameters.merge_from(&self.parameters);
        *self = Self::new(
            self.id.clone(),
            self.source.clone(),
            metadata.clone(),
            self.position,
            self.rotation,
            gui_metadata.clone(),
            ports.to_vec(),
            parameters,
            variable_definition.clone(),
            constraint_definition.clone(),
            required_port_groups.to_vec(),
        );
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

    /// Returns the ordered variable definitions from the child component.
    ///
    /// Known built-ins use their registry definition's variable definitions.
    #[must_use]
    pub const fn variables(&self) -> &VariableObjectDefinition {
        &self.variables
    }

    /// Returns the declarative constraint definitions from the child component.
    ///
    /// Known built-ins use their registry definition's constraints.
    #[must_use]
    pub const fn constraints(&self) -> &ConstraintObjectDefinition {
        &self.constraints
    }

    /// Returns the BLAKE3 hash of the external interface: child metadata, GUI
    /// metadata, ports, parameter definitions, variable definitions, constraints,
    /// and required-port groups.
    ///
    /// Equals the child [`ComponentFile::interface_hash`]
    /// when this snapshot matches it, so a mismatch indicates a stale snapshot.
    #[must_use]
    pub const fn interface_hash(&self) -> [u8; 32] {
        self.interface_hash
    }

    /// Compares the stored interface to the registered definition without normalizing the input.
    ///
    /// Returns `None` for a non-built-in source or an unregistered built-in key.
    #[must_use]
    pub fn matches_registered_interface(
        instance: &hrafnix_domain::constant::ComponentInstance,
    ) -> Option<bool> {
        let ComponentSource::Builtin { key } = instance.source() else {
            return None;
        };
        registry::get(key)?;
        let ports: Vec<_> = instance.ports().iter().map(Port::from).collect();
        let mut groups = instance.required_port_groups().to_vec();
        for group in &mut groups {
            group.sort_unstable();
        }
        groups.sort_unstable();
        let stored_hash = interface_hash(
            &instance.metadata().into(),
            instance.gui_metadata(),
            &ports,
            instance.parameters().definition(),
            instance.variables(),
            instance.constraints(),
            &groups,
        );
        Some(stored_hash == Self::from(instance).interface_hash())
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
        self.variables.launder(store);
        self.constraints.launder(store);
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
            && self.variables == other.variables
            && self.constraints == other.constraints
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
    use crate::data::component::ComponentFile;
    use crate::data::connection::Connection;
    use crate::data::interface_component::InterfaceComponent;
    use crate::data::metadata_general::MetadataFile;
    use crate::data::port::Port;
    use crate::data::translations::TranslationsFile;
    use crate::scheme::writer::FORMAT_MINIMUM_VERSION;
    use hrafnix_datastore::definition::{
        ConstraintObjectDefinition, ParameterObjectDefinition, StringDefinition,
        VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_domain::Icon;
    use hrafnix_domain::constant::PortGuiMetadata;
    use hrafnix_domain::constant::connection_line::ConnectionLine;
    use hrafnix_domain::constant::port_location::PortLocation;
    use hrafnix_domain::constant::{
        dimension::Dimension, metadata_gui::GuiMetadata, position::Position, rotation::Rotation,
    };
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
    use hrafnix_domain::source::ComponentSource;
    use hrafnix_keys::{ParameterKey, PortKey, component_key, port_key};
    use std::collections::BTreeMap;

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
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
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

    fn power_port(id: PortKey, required: bool) -> Port {
        Port::new(
            id,
            "Flow".into(),
            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
            PortGuiMetadata::new(PortLocation::new(0, 5)),
            required,
        )
    }

    /// A component exposing `flow`, which inherits the requirement of a nested
    /// pump's `inlet`, with string parameter `p_s` (default `a`) and `p_new`.
    fn child_component() -> ComponentFile {
        let pump = ComponentInstance::new(
            component_key!("pump").into(),
            ComponentSource::File {
                path: "pump.hxc".into(),
            },
            MetadataFile::new(
                "Pump".into(),
                "".into(),
                "".into(),
                MinimumVersion::new(0, 3),
            ),
            Position::new(0, 0),
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("pump.svg".into())),
            vec![power_port(port_key!("inlet").into(), true)],
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
            Vec::new(),
        );
        ComponentFile::new(
            MetadataFile::new(
                "Child".into(),
                "".into(),
                "".into(),
                MinimumVersion::new(0, 0),
            ),
            ComponentSource::File {
                path: "child.hxc".into(),
            },
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            vec![power_port(port_key!("flow").into(), false)],
            Vec::new(),
            Vec::new(),
            vec![pump],
            vec![InterfaceComponent::new(
                component_key!("flow_point").into(),
                port_key!("flow").into(),
                Position::new(40, 0),
                Rotation::Degrees0,
            )],
            vec![Connection::new(
                component_key!("pump").into(),
                port_key!("inlet").into(),
                component_key!("flow_point").into(),
                port_key!("flow").into(),
                ConnectionLine::new(Vec::new()),
            )],
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::builder()
                .with(
                    ParameterKey::new("p_s".into()).unwrap(),
                    StringDefinition::new_with_default("New string", "a"),
                )
                .with(
                    ParameterKey::new("p_new".into()).unwrap(),
                    StringDefinition::new_with_default("Added", "x"),
                )
                .finish(),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::default(),
        )
        .unwrap()
    }

    #[test]
    fn instances_from_component_files_copy_the_external_interface() {
        let child = child_component();
        let source = ComponentSource::File {
            path: "child.hxc".into(),
        };
        let instance = ComponentInstance::from_component_file(
            component_key!("composite").into(),
            Position::new(20, 30),
            Rotation::Degrees90,
            &child,
        );
        assert_eq!(instance.interface_hash(), child.interface_hash());
        assert_eq!(instance.id().as_str(), "composite");
        assert_eq!(instance.source(), &source);
        assert_eq!(instance.position(), Position::new(20, 30));
        assert_eq!(instance.rotation(), Rotation::Degrees90);
        assert_eq!(instance.metadata(), child.metadata());
        assert_eq!(
            instance.metadata().minimum_version(),
            MinimumVersion::new(0, 3)
        );
        assert_eq!(instance.gui_metadata(), child.gui_metadata());
        assert_eq!(instance.ports(), child.ports());
        assert!(instance.ports().iter().all(Port::required));
        assert_eq!(
            instance.required_port_groups(),
            child.required_port_groups()
        );
        assert_eq!(
            instance.required_port_groups(),
            [vec![PortKey::from(port_key!("flow"))]]
        );
        assert_eq!(
            instance.parameters(),
            &ParameterObjectFrozen::new(child.parameter_definition().clone())
        );
    }

    /// An outdated snapshot from `source` whose `p_s` value is `b`.
    fn stale_instance(source: ComponentSource) -> ComponentInstance {
        ComponentInstance::new(
            component_key!("composite").into(),
            source,
            MetadataFile::new(
                "Stale".into(),
                "".into(),
                "".into(),
                MinimumVersion::new(0, 0),
            ),
            Position::new(20, 30),
            Rotation::Degrees180,
            GuiMetadata::new(Dimension::new(20, 20), Icon::File("stale.svg".into())),
            vec![power_port(port_key!("stale").into(), false)],
            ParameterObjectFrozen::new(
                ParameterObjectDefinition::builder()
                    .with(
                        ParameterKey::new("p_s".into()).unwrap(),
                        StringDefinition::new_with_default("Old string", "b"),
                    )
                    .with(
                        ParameterKey::new("p_removed".into()).unwrap(),
                        StringDefinition::new_with_default("Removed", "r"),
                    )
                    .finish(),
            ),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
            vec![vec![port_key!("stale").into()]],
        )
    }

    #[test]
    fn registered_interface_check_compares_the_original_builtin_snapshot() {
        use hrafnix_domain::constant::ComponentInstance as Snapshot;
        use hrafnix_keys::builtin_component_key;

        let instance = stale_instance(ComponentSource::File {
            path: "child.hxc".into(),
        });
        let snapshot = |key| {
            Snapshot::new(
                instance.id().clone(),
                ComponentSource::Builtin { key },
                instance.metadata().into(),
                instance.position(),
                instance.rotation(),
                instance.gui_metadata().clone(),
                instance.ports().iter().map(Into::into).collect(),
                instance.parameters().clone(),
                instance.variables().clone(),
                instance.constraints().clone(),
                instance.required_port_groups().to_vec(),
            )
        };
        let stale = snapshot(builtin_component_key!("signal", "gain", 1).into());
        assert_eq!(
            ComponentInstance::matches_registered_interface(&stale),
            Some(false)
        );
        let normalized = Snapshot::from(&ComponentInstance::from(&stale));
        assert_eq!(
            ComponentInstance::matches_registered_interface(&normalized),
            Some(true)
        );
        let unknown = snapshot(builtin_component_key!("builtin", "unknown", 1).into());
        assert_eq!(
            ComponentInstance::matches_registered_interface(&unknown),
            None
        );
    }

    #[test]
    fn merging_component_files_refreshes_snapshots_and_keeps_parameter_values() {
        let child = child_component();
        let mut instance = stale_instance(ComponentSource::File {
            path: "child.hxc".into(),
        });
        assert_ne!(instance.interface_hash(), child.interface_hash());
        let expected = ComponentInstance::from_component_file(
            component_key!("composite").into(),
            instance.position(),
            instance.rotation(),
            &child,
        );

        instance.merge_from_component_file(&child);

        assert_eq!(instance.interface_hash(), child.interface_hash());
        assert_eq!(instance.instance_hash(), expected.instance_hash());
        assert_eq!(instance.id().as_str(), "composite");
        assert_eq!(instance.position(), Position::new(20, 30));
        assert_eq!(instance.rotation(), Rotation::Degrees180);
        assert_eq!(instance.metadata(), child.metadata());
        assert_eq!(instance.gui_metadata(), child.gui_metadata());
        assert_eq!(instance.ports(), child.ports());
        assert_eq!(
            instance.required_port_groups(),
            child.required_port_groups()
        );
        let parameters = instance.parameters();
        assert_eq!(parameters.definition(), child.parameter_definition());
        let kept = parameters.get("p_s").unwrap().get_string().unwrap();
        assert_eq!(kept.value(), "b");
        assert_eq!(kept.definition().description(), "New string");
        let added = parameters.get("p_new").unwrap().get_string().unwrap();
        assert_eq!(added.value(), "x");
        assert!(parameters.get("p_removed").is_none());
    }

    #[test]
    fn merging_component_files_from_other_sources_changes_nothing() {
        let child = child_component();
        for source in [
            ComponentSource::File {
                path: "other.hxc".into(),
            },
            ComponentSource::Builtin {
                key: hrafnix_keys::builtin_component_key!("builtin", "unknown", 1).into(),
            },
        ] {
            let mut instance = stale_instance(source);
            let original = instance.clone();
            instance.merge_from_component_file(&child);
            assert_eq!(instance, original);
            assert_eq!(instance.interface_hash(), original.interface_hash());
        }
    }

    #[test]
    fn merging_component_instances_copies_snapshots_and_keeps_parameter_values() {
        let child = child_component();
        let source = ComponentSource::File {
            path: "child.hxc".into(),
        };
        let mut expected = stale_instance(source.clone());
        expected.merge_from_component_file(&child);
        let updated = ComponentInstance::from_component_file(
            component_key!("updated").into(),
            Position::new(0, 0),
            Rotation::Degrees0,
            &child,
        );

        let mut instance = stale_instance(source);
        instance.merge_from_component_instance(&updated);

        assert_eq!(instance, expected);
        assert_eq!(instance.interface_hash(), updated.interface_hash());
        assert_eq!(instance.id().as_str(), "composite");
        assert_eq!(instance.position(), Position::new(20, 30));
        assert_eq!(instance.rotation(), Rotation::Degrees180);
        let kept = instance
            .parameters()
            .get("p_s")
            .unwrap()
            .get_string()
            .unwrap();
        assert_eq!(kept.value(), "b");
        assert!(instance.parameters().get("p_removed").is_none());
    }

    #[test]
    fn merging_component_instances_from_other_sources_changes_nothing() {
        let updated = ComponentInstance::from_component_file(
            component_key!("updated").into(),
            Position::new(0, 0),
            Rotation::Degrees0,
            &child_component(),
        );
        let mut instance = stale_instance(ComponentSource::File {
            path: "other.hxc".into(),
        });
        let original = instance.clone();
        instance.merge_from_component_instance(&updated);
        assert_eq!(instance, original);
        assert_eq!(instance.interface_hash(), original.interface_hash());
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
