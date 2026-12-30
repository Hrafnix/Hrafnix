//! Simulation implementation for `hydraulic::differential_pressure_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Sub;

/// Measures `p_a - p_b` (`Pa`) between two passive hydraulic read ports.
#[derive(Debug)]
struct DifferentialPressureSensor {
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
    /// Bound `output` scalar port.
    output: PortHandle,
}

impl SignalComponent for DifferentialPressureSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let output = self.output;
        let dp = ports
            .hydraulic(port_a)?
            .pressure
            .sub(ports.hydraulic(port_b)?.pressure);
        ports.set_signal_scalar(output, dp)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let output = self.output;
        let dp = ports
            .hydraulic(port_a)?
            .pressure
            .sub(ports.hydraulic(port_b)?.pressure);
        ports.set_signal_scalar(output, dp)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::differential_pressure_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(
        DifferentialPressureSensor {
            port_a,
            port_b,
            output,
        },
    ))
}
