//! TLM Q-type simulation implementation for `mechanical::free_length_wall` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg};

/// One-sided translational stop wall at `p_stop_position` with viscous damping in free motion.
#[derive(Debug)]
struct FreeLengthWall {
    /// Viscous damping in free motion (`N*s/m`).
    damping: f64,
    /// Hard-stop wall position (`m`).
    stop_position: f64,
    /// Current boundary position (`m`).
    position: f64,
    /// Previous boundary velocity (`m/s`).
    velocity: f64,
    /// Bound `mechanical` port handle.
    port: Option<PortHandle>,
}

impl QComponent for FreeLengthWall {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = ports.port("mechanical")?;
        self.port = Some(handle);
        let node = ports.translational_mechanical(handle)?;
        self.position = node.position.min(self.stop_position);
        self.velocity = node.velocity;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = match self.port {
            Some(handle) => handle,
            None => ports.port("mechanical")?,
        };
        let (c, zc) = {
            let node = ports.translational_mechanical(handle)?;
            (node.wave_variable, node.char_impedance)
        };

        let denom = self.damping.add(zc).max(1e-9);
        let mut v_new = c.neg().div(denom);
        let mut x_new = self
            .position
            .add(0.5_f64.mul(context.time_step()).mul(v_new.add(self.velocity)));

        if x_new >= self.stop_position {
            x_new = self.stop_position;
            if v_new > 0.0 {
                v_new = 0.0;
            }
        }

        let f = c.add(zc.mul(v_new));
        self.position = x_new;
        self.velocity = v_new;

        let node = ports.translational_mechanical_mut(handle)?;
        node.position = x_new;
        node.velocity = v_new;
        node.force = f;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::free_length_wall` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let stop_position = extract_number(parameters, "p_stop_position")?;
    Ok(SimulationComponent::from_q(FreeLengthWall {
        damping,
        stop_position,
        position: 0.0,
        velocity: 0.0,
        port: None,
    }))
}
