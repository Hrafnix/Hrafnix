//! TLM Q-type simulation implementation for `electric::battery` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Battery model with internal conductance, open-circuit voltage curve `U_nom * soc^exp`,
/// and integrated state of charge (`soc` in `[0, 1]`).
#[derive(Debug)]
struct ElectricBattery {
    /// Internal conductance (`S`).
    conductance: f64,
    /// Nominal open-circuit voltage (`V`).
    nominal_voltage: f64,
    /// Charge capacity (`C = A*s`).
    capacity: f64,
    /// Discharge curve exponent.
    discharge_exponent: f64,
    /// Current state of charge in `[0, 1]`.
    soc: f64,
    /// Bound `electric` port.
    electric: PortHandle,
    /// Bound `soc` signal output.
    soc_port: PortHandle,
    /// Bound `voltage` signal output.
    voltage_port: PortHandle,
}

impl ElectricBattery {
    /// Computes open-circuit voltage from current `soc`.
    fn open_circuit_voltage(&self) -> f64 {
        if self.soc <= 0.0 {
            0.0
        } else {
            self.nominal_voltage
                .mul(libm::pow(self.soc, self.discharge_exponent))
        }
    }
}

impl QComponent for ElectricBattery {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let electric = self.electric;
        let soc_port = self.soc_port;
        let voltage_port = self.voltage_port;

        let u_oc = self.open_circuit_voltage();
        ports.electric_mut(electric)?.voltage = u_oc;
        ports.set_signal_scalar(soc_port, self.soc)?;
        ports.set_signal_scalar(voltage_port, u_oc)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let electric = self.electric;
        let soc_port = self.soc_port;
        let voltage_port = self.voltage_port;

        let (c, zc) = {
            let node = ports.electric(electric)?;
            (node.wave_variable, node.char_impedance)
        };
        let u_oc = self.open_circuit_voltage();
        let g = self.conductance;
        // Positive `current` flows from the battery into the connected node: u = u_oc - i/G = c + Zc*i.
        let i = g.mul(u_oc.sub(c)).div(1.0_f64.add(g.mul(zc)));
        let u = c.add(i.mul(zc));

        if self.capacity > 0.0 {
            self.soc = self
                .soc
                .sub(i.mul(context.time_step()).div(self.capacity))
                .clamp(0.0, 1.0);
        }

        let node = ports.electric_mut(electric)?;
        node.voltage = u;
        node.current = i;

        ports.set_signal_scalar(soc_port, self.soc)?;
        ports.set_signal_scalar(voltage_port, u)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::battery` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let conductance = extract_number(parameters, "p_conductance")?;
    let nominal_voltage = extract_number(parameters, "p_nominal_voltage")?;
    let capacity = extract_number(parameters, "p_capacity")?;
    let discharge_exponent = extract_number(parameters, "p_discharge_exponent")?;
    let electric = ports.port("electric")?;
    let soc_port = ports.port("soc")?;
    let voltage_port = ports.port("voltage")?;
    Ok(SimulationComponent::from_q(ElectricBattery {
        conductance,
        nominal_voltage,
        capacity,
        discharge_exponent,
        soc: 1.0,
        electric,
        soc_port,
        voltage_port,
    }))
}
