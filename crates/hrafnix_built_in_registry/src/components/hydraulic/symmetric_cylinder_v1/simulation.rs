//! TLM C-type simulation implementation for `hydraulic::symmetric_cylinder` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, MultiPortHandle, PortData, PortHandle, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Double-acting hydraulic cylinder coupling multi-port chambers `a`/`b` to translational port
/// `mechanical`.
#[derive(Debug)]
struct SymmetricHydraulicCylinder {
    /// Chamber 1 piston area (`m^2`).
    area1: f64,
    /// Chamber 2 piston area (`m^2`).
    area2: f64,
    /// Total stroke (`m`).
    stroke: f64,
    /// Chamber 1 dead volume (`m^3`).
    dead_v1: f64,
    /// Chamber 2 dead volume (`m^3`).
    dead_v2: f64,
    /// Viscous piston damping (`N*s/m`).
    damping: f64,
    /// Fluid bulk modulus (`Pa`).
    bulk_modulus: f64,
    /// Internal cross-piston leakage coefficient (`m^3 / (s * Pa)`).
    leakage: f64,
    /// Chamber 1 pressure (`Pa`).
    p1: f64,
    /// Chamber 2 pressure (`Pa`).
    p2: f64,
    /// Bound `a` hydraulic multiport.
    port_a: Option<MultiPortHandle>,
    /// Bound `b` hydraulic multiport.
    port_b: Option<MultiPortHandle>,
    /// Bound `mechanical` translational port.
    mechanical: PortHandle,
}

impl CComponent for SymmetricHydraulicCylinder {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;

        let x = ports
            .translational_mechanical(mechanical)?
            .position
            .clamp(0.0, self.stroke);
        let v1 = self.dead_v1.add(self.area1.mul(x)).max(1e-9);
        let v2 = self
            .dead_v2
            .add(self.area2.mul(self.stroke.sub(x)))
            .max(1e-9);
        let zc1 = self.bulk_modulus.div(v1).mul(context.time_step());
        let zc2 = self.bulk_modulus.div(v2).mul(context.time_step());

        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            if n > 0 {
                self.p1 = ports.hydraulic_subport(a, 0)?.pressure;
            }
            for i in 0..n {
                let node = ports.hydraulic_subport_mut(a, i)?;
                node.wave_variable = self.p1;
                node.char_impedance = zc1;
            }
        }
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            if n > 0 {
                self.p2 = ports.hydraulic_subport(b, 0)?.pressure;
            }
            for i in 0..n {
                let node = ports.hydraulic_subport_mut(b, i)?;
                node.wave_variable = self.p2;
                node.char_impedance = zc2;
            }
        }
        let m = ports.translational_mechanical_mut(mechanical)?;
        m.wave_variable = self.area1.mul(self.p1).sub(self.area2.mul(self.p2));
        m.char_impedance = self.damping;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;

        let (x_raw, vel) = {
            let m = ports.translational_mechanical(mechanical)?;
            (m.position, m.velocity)
        };
        let x = x_raw.clamp(0.0, self.stroke);
        let dt = context.time_step();

        let mut q1_in = 0.0_f64;
        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            for i in 0..n {
                q1_in = q1_in.add(ports.hydraulic_subport(a, i)?.flow);
            }
        }
        let mut q2_in = 0.0_f64;
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                q2_in = q2_in.add(ports.hydraulic_subport(b, i)?.flow);
            }
        }

        let q_leak = self.leakage.mul(self.p1.sub(self.p2));
        let v1 = self.dead_v1.add(self.area1.mul(x)).max(1e-9);
        let v2 = self
            .dead_v2
            .add(self.area2.mul(self.stroke.sub(x)))
            .max(1e-9);
        let zc1 = self.bulk_modulus.div(v1).mul(dt);
        let zc2 = self.bulk_modulus.div(v2).mul(dt);

        let dp1 = self
            .bulk_modulus
            .div(v1)
            .mul(q1_in.sub(self.area1.mul(vel)).sub(q_leak))
            .mul(dt);
        let dp2 = self
            .bulk_modulus
            .div(v2)
            .mul(q2_in.add(self.area2.mul(vel)).add(q_leak))
            .mul(dt);
        self.p1 = self.p1.add(dp1).max(0.0);
        self.p2 = self.p2.add(dp2).max(0.0);

        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            for i in 0..n {
                let node = ports.hydraulic_subport_mut(a, i)?;
                node.wave_variable = self.p1;
                node.char_impedance = zc1;
            }
        }
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                let node = ports.hydraulic_subport_mut(b, i)?;
                node.wave_variable = self.p2;
                node.char_impedance = zc2;
            }
        }

        let z_mech = self
            .damping
            .add(self.area1.mul(self.area1).mul(zc1))
            .add(self.area2.mul(self.area2).mul(zc2));
        let f_wave = self
            .area1
            .mul(self.p1)
            .sub(self.area2.mul(self.p2))
            .sub(self.damping.mul(vel));
        let m = ports.translational_mechanical_mut(mechanical)?;
        m.wave_variable = f_wave;
        m.char_impedance = z_mech;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::symmetric_cylinder` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let area1 = extract_number(parameters, "p_piston_area")?;
    let area2 = area1;
    let stroke = extract_number(parameters, "p_stroke")?;
    let dead_v1 = extract_number(parameters, "p_dead_volume_1")?;
    let dead_v2 = extract_number(parameters, "p_dead_volume_2")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let bulk_modulus = extract_number(parameters, "p_bulk_modulus")?;
    let leakage = extract_number(parameters, "p_leakage_coefficient")?;
    let port_a = ports.multi_port("a").ok();
    let port_b = ports.multi_port("b").ok();
    let mechanical = ports.port("mechanical")?;
    Ok(SimulationComponent::from_c(SymmetricHydraulicCylinder {
        area1,
        area2,
        stroke,
        dead_v1,
        dead_v2,
        damping,
        bulk_modulus,
        leakage,
        p1: 100_000.0,
        p2: 100_000.0,
        port_a,
        port_b,
        mechanical,
    }))
}
