//! Simulation implementation for `signal::lookup_table_2d` v1.

use crate::definitions::built_in_component_definition::extract_table_rows;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// 2D lookup table interpolating `(x, y) -> z` via inverse-distance weighting with exact sample hits.
#[derive(Debug)]
struct LookupTable2D {
    /// Table rows `(x, y, z)`.
    points: Vec<(f64, f64, f64)>,
    /// Bound `in1` (`x`) port handle.
    in1: PortHandle,
    /// Bound `in2` (`y`) port handle.
    in2: PortHandle,
    /// Bound `output` (`z`) port handle.
    output: PortHandle,
}

impl LookupTable2D {
    /// Evaluates 2D interpolation at `(x, y)`.
    fn eval(&self, x: f64, y: f64) -> f64 {
        if self.points.is_empty() {
            return 0.0;
        }
        let mut weight_sum = 0.0_f64;
        let mut value_sum = 0.0_f64;
        for &(px, py, pz) in &self.points {
            let dx = x.sub(px);
            let dy = y.sub(py);
            let dist_sq = dx.mul(dx).add(dy.mul(dy));
            if dist_sq <= 1e-24 {
                return pz;
            }
            let w = 1.0_f64.div(dist_sq);
            weight_sum = weight_sum.add(w);
            value_sum = value_sum.add(w.mul(pz));
        }
        if weight_sum == 0.0 {
            0.0
        } else {
            value_sum.div(weight_sum)
        }
    }
}

impl SignalComponent for LookupTable2D {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let value = self.eval(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let value = self.eval(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::lookup_table_2d` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_table` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let rows = extract_table_rows(parameters, "p_table")?;
    let points = rows
        .into_iter()
        .filter_map(|row| Some((*row.first()?, *row.get(1)?, *row.get(2)?)))
        .collect();
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(LookupTable2D {
        points,
        in1,
        in2,
        output,
    }))
}
