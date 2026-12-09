use crate::common::hash::instance_interface_hash;
use crate::data::port::Port;
pub use crate::data::project::ProjectPackage;
pub use hrafnix_common::project::PackageVersion;
pub use hrafnix_common::source::ComponentSource;
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
use hrafnix_gui_common::constant::position::Position;
use hrafnix_keys::ComponentKey;
use hrafnix_shareable_string::SharedStringStore;

/// A saved instance of a file-defined or built-in component.
#[derive(Debug, Clone)]
pub struct ComponentInstance {
    /// Identifier unique within the containing model or component.
    id: ComponentKey,
    /// Unresolved reference to the instance's component definition.
    source: ComponentSource,
    /// Position in the containing drawing.
    position: Position,
    /// Saved dimensions, rotation, and icon.
    gui_metadata: GuiMetadata,
    /// Saved functional ports and their drawing metadata.
    ports: Vec<Port>,
    /// Ordered parameter definitions and current unevaluated expressions.
    parameters: ParameterObjectFrozen,
    /// BLAKE3 hash of the saved source, GUI, ports, and parameter interface.
    interface_hash: [u8; 32],
}

impl ComponentInstance {
    /// Creates a new component instance and computes its interface hash.
    #[must_use]
    pub(crate) fn new(
        id: ComponentKey,
        source: ComponentSource,
        position: Position,
        gui_metadata: GuiMetadata,
        ports: Vec<Port>,
        parameters: ParameterObjectFrozen,
    ) -> Self {
        let interface_hash =
            instance_interface_hash(&source, &gui_metadata, &ports, parameters.definition());
        Self {
            id,
            source,
            position,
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

    /// Returns the unresolved reference to the instance's component definition.
    #[must_use]
    pub const fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns the position in the containing drawing.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the saved dimensions, rotation, and icon.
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

    /// Returns the BLAKE3 hash of the saved source, GUI, ports, and parameter interface.
    #[must_use]
    pub const fn interface_hash(&self) -> [u8; 32] {
        self.interface_hash
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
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
            && self.source == other.source
            && self.position == other.position
            && self.gui_metadata == other.gui_metadata
            && self.ports == other.ports
            && self.parameters == other.parameters
    }
}
