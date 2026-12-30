//! TLM Q-type simulation implementation for `hydraulic::piston_accumulator` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Gas-charged piston hydraulic accumulator with piston mass, viscous friction, and stroke stops.
#[derive(Debug)]
struct PistonAccumulator {
    /// Piston area `A` (`m^2`).
    area: f64,
    /// Maximum piston stroke `S` (`m`).
    stroke: f64,
    /// Viscous piston damping `B` (`N*s/m`).
    damping: f64,
    /// Piston mass `m` (`kg`).
    mass: f64,
    /// Polytropic exponent `n`.
    gamma: f64,
    /// Precharge gas pressure `p_0` (`Pa`).
    precharge: f64,
    /// Current piston position `x` in `[0, stroke]` (`x = 0` = full gas volume).
    position: f64,
    /// Current piston velocity (`m/s`).
    velocity: f64,
    /// Bound `hydraulic` port.
    hydraulic: PortHandle,
    /// Bound `gas_pressure` signal output.
    gas_pressure_port: PortHandle,
    /// Bound `gas_volume` signal output.
    gas_volume_port: PortHandle,
}

impl PistonAccumulator {
    /// Returns current gas volume (`m^3`).
    fn gas_volume(&self) -> f64 {
        let total = self.area.mul(self.stroke);
        self.area
            .mul(self.stroke.sub(self.position))
            .clamp(total.mul(0.05), total)
    }

    /// Computes gas pressure from current `position`.
    fn gas_pressure(&self) -> f64 {
        let total = self.area.mul(self.stroke);
        let ratio = total.div(self.gas_volume().max(1e-9));
        self.precharge.mul(libm::pow(ratio, self.gamma))
    }
}

impl QComponent for PistonAccumulator {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let gp = self.gas_pressure_port;
        let gv = self.gas_volume_port;

        self.position = 0.0;
        self.velocity = 0.0;
        ports.set_signal_scalar(gp, self.gas_pressure())?;
        ports.set_signal_scalar(gv, self.gas_volume())?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let hydraulic = self.hydraulic;
        let gp = self.gas_pressure_port;
        let gv = self.gas_volume_port;

        let (c, zc) = {
            let node = ports.hydraulic(hydraulic)?;
            (node.wave_variable, node.char_impedance)
        };

        let p_gas = self.gas_pressure();
        let dt = context.time_step();
        let a2 = self.area.mul(self.area);
        let f_drive = self.area.mul(c.sub(p_gas));
        let total_damp = self.damping.add(a2.mul(zc));
        let mut v_new = self
            .mass
            .mul(self.velocity)
            .add(dt.mul(f_drive))
            .div(self.mass.add(dt.mul(total_damp)));
        let mut x_new = self.position.add(dt.mul(v_new));
        if x_new < 0.0 {
            x_new = 0.0;
            v_new = 0.0;
        } else if x_new > self.stroke {
            x_new = self.stroke;
            v_new = 0.0;
        }
        self.position = x_new;
        self.velocity = v_new;

        let q = self.area.mul(v_new).neg();
        let p_port = c.add(zc.mul(q)).max(0.0);

        let node = ports.hydraulic_mut(hydraulic)?;
        node.flow = q;
        node.pressure = p_port;

        ports.set_signal_scalar(gp, self.gas_pressure())?;
        ports.set_signal_scalar(gv, self.gas_volume())?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::piston_accumulator` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let area = extract_number(parameters, "p_piston_area")?;
    let stroke = extract_number(parameters, "p_stroke")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let mass = extract_number(parameters, "p_mass")?;
    let gamma = extract_number(parameters, "p_polytropic_exponent")?;
    let precharge = extract_number(parameters, "p_precharge_pressure")?;
    let hydraulic = ports.port("hydraulic")?;
    let gas_pressure_port = ports.port("gas_pressure")?;
    let gas_volume_port = ports.port("gas_volume")?;
    Ok(SimulationComponent::from_q(PistonAccumulator {
        area,
        stroke,
        damping,
        mass,
        gamma,
        precharge,
        position: 0.0,
        velocity: 0.0,
        hydraulic,
        gas_pressure_port,
        gas_volume_port,
    }))
}
