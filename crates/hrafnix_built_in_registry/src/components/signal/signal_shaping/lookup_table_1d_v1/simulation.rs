//! Simulation implementation for `signal::lookup_table_1d` v1.

use crate::definitions::built_in_component_definition::extract_table_rows;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Piecewise linear 1D lookup table with boundary clamping.
#[derive(Debug)]
struct LookupTable1D {
    /// Sorted `(x, y)` pairs.
    points: Vec<(f64, f64)>,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl LookupTable1D {
    /// Evaluates piecewise linear interpolation at `x` with boundary clamping.
    fn eval(&self, x: f64) -> f64 {
        let Some(&(first_x, first_y)) = self.points.first() else {
            return 0.0;
        };
        if x <= first_x {
            return first_y;
        }
        let Some(&(last_x, last_y)) = self.points.last() else {
            return first_y;
        };
        if x >= last_x {
            return last_y;
        }
        for pair in self.points.windows(2) {
            if let [a, b] = pair
                && x >= a.0
                && x <= b.0
            {
                let dx = b.0.sub(a.0);
                if dx == 0.0 {
                    return a.1;
                }
                let t = x.sub(a.0).div(dx);
                return a.1.add(t.mul(b.1.sub(a.1)));
            }
        }
        last_y
    }
}

impl SignalComponent for LookupTable1D {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = self.eval(ports.signal_scalar(input)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = self.eval(ports.signal_scalar(input)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::lookup_table_1d` v1.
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
    let mut points: Vec<(f64, f64)> = rows
        .into_iter()
        .filter_map(|row| Some((*row.first()?, *row.get(1)?)))
        .collect();
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(LookupTable1D {
        points,
        input,
        output,
    }))
}
