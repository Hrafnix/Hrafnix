//! TLM Q-type simulation implementation for `electric::current_controller` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// First-order electric current controller between ports `a` and `b` tracking `current_ref`.
#[derive(Debug)]
struct CurrentController {
    /// Internal resistance (`Ohm`).
    resistance: f64,
    /// Control loop break frequency (`rad/s`).
    wc: f64,
    /// Minimum terminal voltage (`V`).
    u_min: f64,
    /// Maximum terminal voltage (`V`).
    u_max: f64,
    /// Minimum output current (`A`).
    i_min: f64,
    /// Maximum output current (`A`).
    i_max: f64,
    /// Filtered current state (`A`).
    current: f64,
    /// Previous reference current (`A`).
    prev_ref: f64,
    /// Bound `a` electric port.
    port_a: Option<PortHandle>,
    /// Bound `b` electric port.
    port_b: Option<PortHandle>,
    /// Bound `current_ref` signal input.
    current_ref: Option<PortHandle>,
}

impl QComponent for CurrentController {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        let current_ref = ports.port("current_ref")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);
        self.current_ref = Some(current_ref);
        let r0 = ports.signal_scalar(current_ref)?.clamp(self.i_min, self.i_max);
        self.prev_ref = r0;
        self.current = r0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = match self.port_a {
            Some(handle) => handle,
            None => ports.port("a")?,
        };
        let port_b = match self.port_b {
            Some(handle) => handle,
            None => ports.port("b")?,
        };
        let ref_port = match self.current_ref {
            Some(handle) => handle,
            None => ports.port("current_ref")?,
        };

        let i_ref = ports.signal_scalar(ref_port)?.clamp(self.i_min, self.i_max);
        let k = 2.0_f64.div(context.time_step());
        let a0 = self.wc.add(k);
        let i_filtered = self
            .wc
            .mul(i_ref.add(self.prev_ref))
            .sub(self.wc.sub(k).mul(self.current))
            .div(a0)
            .clamp(self.i_min, self.i_max);
        self.prev_ref = i_ref;
        self.current = i_filtered;

        let (c1, zc1) = {
            let a = ports.electric(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, zc2) = {
            let b = ports.electric(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        // Respect terminal voltage limits across resistance + impedance.
        let r_eff = self.resistance.max(1e-9);
        let i_max_v = self.u_max.sub(c2).div(r_eff.add(zc2));
        let i_min_v = self.u_min.sub(c2).div(r_eff.add(zc2));
        let i2 = i_filtered.clamp(i_min_v.min(i_max_v), i_min_v.max(i_max_v));
        let i1 = i2.neg();
        let u1 = c1.add(i1.mul(zc1));
        let u2 = c2.add(i2.mul(zc2)).clamp(self.u_min, self.u_max);

        let a = ports.electric_mut(port_a)?;
        a.voltage = u1;
        a.current = i1;

        let b = ports.electric_mut(port_b)?;
        b.voltage = u2;
        b.current = i2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::current_controller` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let resistance = extract_number(parameters, "p_resistance")?;
    let wc = extract_number(parameters, "p_break_frequency")?;
    let u_min = extract_number(parameters, "p_minimum_voltage")?;
    let u_max = extract_number(parameters, "p_maximum_voltage")?;
    let i_min = extract_number(parameters, "p_minimum_current")?;
    let i_max = extract_number(parameters, "p_maximum_current")?;
    Ok(SimulationComponent::from_q(CurrentController {
        resistance,
        wc,
        u_min,
        u_max,
        i_min,
        i_max,
        current: 0.0,
        prev_ref: 0.0,
        port_a: None,
        port_b: None,
        current_ref: None,
    }))
}
