use hrafnix_domain::constant::PortGuiMetadata;
use hrafnix_domain::port::PortType;
use hrafnix_keys::ConstPortKey;

/// Re-exports [`PortGuiMetadata`] for use in [`port_definition!`].
#[allow(unused_imports)]
pub(crate) use hrafnix_domain::constant::PortGuiMetadata as __PortGuiMetadata;
/// Re-exports [`PortLocation`] for use in [`port_definition!`].
#[allow(unused_imports)]
pub(crate) use hrafnix_domain::constant::PortLocation as __PortLocation;
/// Re-exports the [`port_key!`] macro for use in [`port_definition!`].
#[allow(unused_imports)]
pub(crate) use hrafnix_keys::port_key as __port_key;

/// Static placement metadata for a component port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortDefinition {
    /// Stable identifier for the port.
    id: ConstPortKey,
    /// Port name to be displayed.
    display_name: &'static str,
    /// Connection role and its supported domain.
    port_type: PortType,
    /// Drawing metadata for the port within its component icon.
    gui_metadata: PortGuiMetadata,
    /// Whether the port is required.
    required: bool,
}

impl PortDefinition {
    /// Backing constructor for [`port_definition!`].
    ///
    /// # Panics
    ///
    /// Panics if the port type is an unresolved unknown placeholder.
    #[must_use]
    pub(crate) const fn __new(
        id: ConstPortKey,
        display_name: &'static str,
        port_type: PortType,
        gui_metadata: PortGuiMetadata,
        required: bool,
    ) -> Self {
        assert!(
            !matches!(port_type, PortType::Unknown),
            "built-in ports must have a concrete type"
        );
        Self {
            id,
            display_name,
            port_type,
            gui_metadata,
            required,
        }
    }

    /// Returns the port identifier.
    #[must_use]
    pub const fn id(&self) -> ConstPortKey {
        self.id
    }

    /// Returns the port name.
    #[must_use]
    pub const fn display_name(&self) -> &'static str {
        self.display_name
    }

    /// Returns the connection role and its supported domain.
    #[must_use]
    pub const fn port_type(&self) -> PortType {
        self.port_type
    }

    /// Returns the port's drawing metadata.
    #[must_use]
    pub const fn gui_metadata(&self) -> PortGuiMetadata {
        self.gui_metadata
    }

    /// Returns whether this port must be connected.
    #[must_use]
    pub const fn required(&self) -> bool {
        self.required
    }
}

/// Creates a [`PortDefinition`] with icon-local drawing coordinates at compile time.
///
/// Expansion is wrapped in a `const` block, so every argument must be a const-compatible
/// (`'static`) expression. The port key and port type are validated at compile time even
/// when the result is bound with a plain `let` instead of `const`.
///
/// # Syntax
/// ```text
/// port_definition!(id, name, port_type, (x, y), required)
/// ```
///
/// # Arguments
/// - `id`: `&'static str` used as the stable identifier for the port.
/// - `name`: `&'static str` name displayed for the port.
/// - `port_type`: [`PortType`] describing the connection role and supported domain.
/// - `(x, y)`: `u16` coordinates in icon-local canvas units, measured from the icon's top-left edge.
/// - `required`: `bool` indicating whether the port is required.
///
/// [`PortType::Unknown`] is not permitted in static built-in definitions. Ports have no
/// individual rotation; instance rotation applies to all of its ports together. Bounds
/// against the component's icon dimensions are checked in [`built_in_component_definition!`].
///
/// # Examples
/// ```text
/// const INPUT: PortDefinition = port_definition!(
///     "input",
///     "Input",
///     PortType::Input(SignalKind::Scalar),
///     (0, 16),
///     true
/// );
///
/// assert_eq!(INPUT.gui_metadata().location(), PortLocation::new(0, 16));
/// ```
macro_rules! port_definition {
    (
        $id:literal,
        $display_name:expr,
        $port_type:expr,
        ($x:expr, $y:expr),
        $required:literal $(,)?
    ) => {
        const {
            let x: u16 = $x;
            let y: u16 = $y;

            #[allow(clippy::disallowed_methods)]
            $crate::definitions::port_definition::PortDefinition::__new(
                $crate::definitions::port_definition::__port_key!($id),
                $display_name,
                $port_type,
                $crate::definitions::port_definition::__PortGuiMetadata::new(
                    $crate::definitions::port_definition::__PortLocation::new(x, y),
                ),
                $required,
            )
        }
    };
}
pub(crate) use port_definition;

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::constant::PortLocation;
    use hrafnix_domain::port::{PowerKind, SignalKind};

    #[test]
    fn macro_sets_port_location() {
        const PORT: PortDefinition = port_definition!(
            "input",
            "Input",
            PortType::Input(SignalKind::Scalar),
            (8, 24),
            true
        );

        assert_eq!(
            PORT.gui_metadata(),
            PortGuiMetadata::new(PortLocation::new(8, 24))
        );
        assert_eq!(PORT.port_type(), PortType::Input(SignalKind::Scalar));
        assert!(PORT.required());
    }

    #[test]
    fn macro_preserves_each_concrete_port_role_and_domain() {
        macro_rules! definitions {
            ($($port_type:expr),+ $(,)?) => {
                &[$(
                    (
                        $port_type,
                        port_definition!(
                            "port",
                            "Port",
                            $port_type,
                            (8, 24),
                            false
                        ),
                    ),
                )+]
            };
        }

        const PORTS: &[(PortType, PortDefinition)] = definitions!(
            PortType::Input(SignalKind::NDimensional),
            PortType::Output(SignalKind::TwoDimensional),
            PortType::BidirectionalSignal(SignalKind::ThreeDimensional),
            PortType::InputMulti(SignalKind::Scalar),
            PortType::Power(PowerKind::Electric, hrafnix_domain::port::PortCausality::C),
            PortType::Power(PowerKind::Electric, hrafnix_domain::port::PortCausality::Q),
            PortType::PowerMulti(
                PowerKind::HydraulicTemperature,
                hrafnix_domain::port::PortCausality::C,
            ),
            PortType::PowerMulti(
                PowerKind::HydraulicTemperature,
                hrafnix_domain::port::PortCausality::Q,
            ),
            PortType::PowerRead(PowerKind::Electric),
            PortType::PetriNet(hrafnix_domain::port::PortCausality::C),
            PortType::PetriNet(hrafnix_domain::port::PortCausality::Q),
            PortType::PetriNetMulti(hrafnix_domain::port::PortCausality::C),
            PortType::PetriNetMulti(hrafnix_domain::port::PortCausality::Q),
        );

        for (expected_type, port) in PORTS {
            assert_eq!(port.port_type(), *expected_type);
            assert_eq!(port.id(), "port");
            assert_eq!(port.display_name(), "Port");
            assert_eq!(
                port.gui_metadata(),
                PortGuiMetadata::new(PortLocation::new(8, 24))
            );
            assert!(!port.required());
        }
    }

    #[test]
    #[should_panic(expected = "built-in ports must have a concrete type")]
    #[allow(clippy::disallowed_methods)]
    fn unknown_port_types_are_rejected() {
        let _ = PortDefinition::__new(
            hrafnix_keys::port_key!("port"),
            "Port",
            PortType::Unknown,
            PortGuiMetadata::new(PortLocation::new(0, 0)),
            false,
        );
    }
}
