//! Simulation implementation for `signal::unit_delay` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Delays a scalar signal by one simulation time step and breaks algebraic loops
/// (matching Hopsan's `SignalUnitDelay`).
#[derive(Debug)]
struct UnitDelay {
    /// Configured initial output (`p_initial_value`), restored on each initialization.
    initial_value: f64,
    /// Previous-step input emitted on the next step (reset to `initial_value` in `initialize`).
    state: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for UnitDelay {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.state = self.initial_value;
        ports.set_finite_signal_scalar(self.output, self.state)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        ports.set_finite_signal_scalar(self.output, self.state)?;
        Ok(())
    }

    fn breaks_algebraic_loop(&self) -> bool {
        true
    }

    fn update_state(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        // Latch the current-step input for emission on the next step.
        self.state = ports.signal_scalar(self.input)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::unit_delay` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_initial_value` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let initial_value = extract_number(parameters, "p_initial_value")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(UnitDelay {
        initial_value,
        state: initial_value,
        input,
        output,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn reinitialize_restores_initial_value() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(1),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut delay = UnitDelay {
            initial_value: 3.5,
            state: 3.5,
            input,
            output,
        };
        let mut nodes = [NodeData::SignalScalar(9.0), NodeData::SignalScalar(0.0)];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            delay.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 3.5);
            delay.update_state(&context, &mut ports).unwrap();
            delay.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 9.0);
        }
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            delay.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 3.5);
        }
    }
}
