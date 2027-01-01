use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "gain", 1);

/// Version 1 definition of the gain component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Gain",
    "Multiplies a scalar input by a constant gain.",
    category = "math",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_gain",
        const_item!(number = const_number!("Gain", default = "1.0")),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("gain.svg"), (32, 32)),
    [
        port_definition!(
            "input",
            "Input",
            PortType::Input(SignalKind::Scalar),
            (0, 16),
            true
        ),
        port_definition!(
            "output",
            "Output",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
    search_terms = ["palette_search_amplifier", "palette_search_scaling"],
);

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::constant::{Dimension, PortGuiMetadata, PortLocation};

    #[test]
    fn gain_definition() {
        let definition = &DEFINITION;
        assert_eq!(
            definition.key(),
            builtin_component_key!("signal", "gain", 1)
        );
        assert_eq!(definition.display_name(), "Gain");
        assert_eq!(
            definition.description(),
            "Multiplies a scalar input by a constant gain."
        );
        assert_eq!(definition.minimum_version(), MinimumVersion::new(0, 1));
        let icon = definition.icon();
        assert_eq!(icon.dimensions(), Dimension::new(32, 32));
        let ports = definition.ports();
        assert_eq!(ports.len(), 2);
        let [input_port, output_port] = ports else {
            panic!("gain should have exactly two ports");
        };
        assert_eq!(input_port.id(), "input");
        assert_eq!(input_port.display_name(), "Input");
        assert_eq!(input_port.port_type(), PortType::Input(SignalKind::Scalar));
        assert_eq!(
            input_port.gui_metadata(),
            PortGuiMetadata::new(PortLocation::new(0, 16))
        );
        assert!(input_port.required());
        assert_eq!(output_port.id(), "output");
        assert_eq!(output_port.display_name(), "Output");
        assert_eq!(
            output_port.port_type(),
            PortType::Output(SignalKind::Scalar)
        );
        assert_eq!(
            output_port.gui_metadata(),
            PortGuiMetadata::new(PortLocation::new(32, 16))
        );
        assert!(!output_port.required());
        assert!(hrafnix_domain::connections::can_connect(
            input_port.port_type(),
            output_port.port_type(),
        ));
    }
}
