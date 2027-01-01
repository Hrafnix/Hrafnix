//! Simulation implementation for `signal::subtract` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, PortHandle, SignalComponent,
    SimulationComponent, SimulationContext,
};
use std::ops::{Add, Sub};

/// Computes `sum(insum) - sum(insub)` across two optional scalar multiports.
#[derive(Debug)]
struct Subtract {
    /// Optional bound `insum` multiport handle (`None` when unconnected).
    insum: Option<MultiPortHandle>,
    /// Optional bound `insub` multiport handle (`None` when unconnected).
    insub: Option<MultiPortHandle>,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl Subtract {
    /// Sums all subports of `handle`, returning `0.0` when `handle` is `None`.
    fn sum_multi(
        ports: &PortData<'_>,
        handle: Option<MultiPortHandle>,
    ) -> Result<f64, MessageCollector> {
        let Some(multi) = handle else {
            return Ok(0.0);
        };
        let count = ports.multi_port_len(multi)?;
        let mut total = 0.0_f64;
        for i in 0..count {
            total = total.add(ports.signal_scalar_subport(multi, i)?);
        }
        Ok(total)
    }
}

impl SignalComponent for Subtract {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let value = Self::sum_multi(ports, self.insum)?.sub(Self::sum_multi(ports, self.insub)?);
        ports.set_signal_scalar(self.output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let value = Self::sum_multi(ports, self.insum)?.sub(Self::sum_multi(ports, self.insub)?);
        ports.set_signal_scalar(self.output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::subtract` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let pos_inputs = ports.multi_port("insum").ok();
    let neg_inputs = ports.multi_port("insub").ok();
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Subtract {
        insum: pos_inputs,
        insub: neg_inputs,
        output,
    }))
}
