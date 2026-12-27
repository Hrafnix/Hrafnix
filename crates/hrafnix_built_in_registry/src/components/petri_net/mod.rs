//! Ideal Petri-net activity diagram component definitions.
//!
//! The `petri_net` plugin provides activity-diagram Petri-net components:
//! action states, transitions, decision/merge nodes, fork/join nodes,
//! initial/final nodes, and connectors. Their discrete state ports use
//! [`PetriNet`](hrafnix_domain::port::PortType::PetriNet) and
//! [`PetriNetMulti`](hrafnix_domain::port::PortType::PetriNetMulti), while
//! event triggers and state readouts use scalar signals. Expression-variable
//! schemas are empty; simulation state and results do not belong in them.

/// An activity diagram action state with a scalar state output.
pub mod action_multi_v1;
/// An activity diagram action state with two Petri-net ports.
pub mod action_v1;
/// Connects two Petri-net ports directly.
pub mod connector_v1;
/// Routes a Petri-net token to one of two branches based on scalar events.
pub mod decision_v1;
/// Transfers a Petri-net token between two states on an event trigger.
pub mod edge_v1;
/// A multi-port final state node.
pub mod final_node_v1;
/// Terminates a Petri-net token on an event trigger.
pub mod final_transition_v1;
/// Splits a Petri-net token into multiple concurrent branches.
pub mod fork_multi_v1;
/// Splits a Petri-net token into two concurrent branches.
pub mod fork_v1;
/// Initiates a Petri-net token on an event trigger.
pub mod initiate_state_v1;
/// Synchronizes multiple concurrent Petri-net branches.
pub mod join_multi_v1;
/// Synchronizes two concurrent Petri-net branches.
pub mod join_v1;
/// Merges multiple alternative Petri-net branches.
pub mod merge_multi_v1;
/// Merges two alternative Petri-net branches.
pub mod merge_v1;

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::connections::can_connect;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::BuiltinComponentKey;

    #[test]
    fn petri_net_definitions_use_petri_net_and_scalar_ports() {
        let mut count = 0;
        for definition in crate::registry::definitions() {
            if definition.key().plugin().as_str() != "petri_net" {
                continue;
            }
            count += 1;
            assert_eq!(definition.minimum_version(), MinimumVersion::new(0, 1));
            assert_eq!(definition.variables().count(), 0);
            for port in definition.ports() {
                assert!(matches!(
                    port.port_type(),
                    PortType::PetriNet(_)
                        | PortType::PetriNetMulti(_)
                        | PortType::Input(SignalKind::Scalar)
                        | PortType::Output(SignalKind::Scalar)
                ));
            }
            let key: BuiltinComponentKey = definition.key().into();
            assert!(std::ptr::eq(
                crate::registry::get(&key).unwrap(),
                definition
            ));
        }
        assert_eq!(count, 14);
    }

    #[test]
    fn petri_net_ports_connect_across_components() {
        let action_port = action_v1::DEFINITION.ports()[0].port_type();
        let edge_port = edge_v1::DEFINITION.ports()[0].port_type();
        let multi_port = action_multi_v1::DEFINITION.ports()[0].port_type();
        assert!(can_connect(action_port, edge_port));
        assert!(can_connect(edge_port, multi_port));
        assert!(!can_connect(action_port, multi_port));
        assert!(!can_connect(
            action_port,
            action_v1::DEFINITION.ports()[2].port_type()
        ));
    }
}
