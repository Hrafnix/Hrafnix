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
    /// Previous-step input emitted on the next step (initially `p_initial_value`).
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
        ports.set_signal_scalar(self.output, self.state)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        ports.set_signal_scalar(self.output, self.state)?;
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
    let state = extract_number(parameters, "p_initial_value")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(UnitDelay {
        state,
        input,
        output,
    }))
}
