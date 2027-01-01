//! Simulation implementation for `signal::logger` v1.

use crate::definitions::built_in_component_definition::{extract_number, extract_string};
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::fmt::Write as _;
use std::fs;
use std::ops::Add;

/// Logs connected scalar inputs at `logging_interval` and writes CSV on finalize when
/// `output_file` is non-empty.
#[derive(Debug)]
struct SignalLogger {
    /// Target CSV file path (no file written when empty).
    output_file: String,
    /// Whether to write row-wise CSV (`true`) or column-wise CSV (`false`).
    row_wise: bool,
    /// Minimum time interval between logged samples (`0.0` logs every step).
    logging_interval: f64,
    /// Next simulation time to record a sample.
    next_log_time: f64,
    /// Recorded `(time, values)` rows.
    rows: Vec<(f64, Vec<f64>)>,
    /// Optional bound `input` multiport handle (`None` when unconnected).
    input: Option<MultiPortHandle>,
}

impl SignalLogger {
    /// Captures all connected subports at `time`.
    fn capture(&mut self, time: f64, ports: &PortData<'_>) -> Result<(), MessageCollector> {
        let mut values = Vec::new();
        if let Some(multi) = self.input {
            let count = ports.multi_port_len(multi)?;
            values.reserve(count);
            for i in 0..count {
                values.push(ports.signal_scalar_subport(multi, i)?);
            }
        }
        self.rows.push((time, values));
        Ok(())
    }
}

impl SignalComponent for SignalLogger {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.rows.clear();
        self.next_log_time = context.time().add(self.logging_interval);
        self.capture(context.time(), ports)
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        if self.logging_interval <= 0.0 || context.time() >= self.next_log_time {
            self.capture(context.time(), ports)?;
            if self.logging_interval > 0.0 {
                while self.next_log_time <= context.time() {
                    self.next_log_time = self.next_log_time.add(self.logging_interval);
                }
            }
        }
        Ok(())
    }

    fn finalize(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        if self.output_file.is_empty() || self.rows.is_empty() {
            return Ok(());
        }
        let mut out = String::new();
        if self.row_wise {
            let _ = write!(out, "time");
            for (t, _) in &self.rows {
                let _ = write!(out, ",{t}");
            }
            out.push('\n');
            let cols = self.rows.first().map_or(0, |(_, vals)| vals.len());
            for col in 0..cols {
                let _ = write!(out, "input_{col}");
                for (_, vals) in &self.rows {
                    let v = vals.get(col).copied().unwrap_or(0.0);
                    let _ = write!(out, ",{v}");
                }
                out.push('\n');
            }
        } else {
            let cols = self.rows.first().map_or(0, |(_, vals)| vals.len());
            let _ = write!(out, "time");
            for col in 0..cols {
                let _ = write!(out, ",input_{col}");
            }
            out.push('\n');
            for (t, vals) in &self.rows {
                let _ = write!(out, "{t}");
                for &v in vals {
                    let _ = write!(out, ",{v}");
                }
                out.push('\n');
            }
        }
        fs::write(&self.output_file, out).map_err(|err| {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "simulation_logger_write_failed",
                )
                .with_param("path", self.output_file.clone())
                .with_param("error", err.to_string())
                .build(),
            );
            errors
        })
    }
}

/// Constructs a [`SimulationComponent`] for `signal::logger` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let output_file = extract_string(parameters, "p_output_file")?;
    let file_type = extract_string(parameters, "p_file_type")?;
    let logging_interval = extract_number(parameters, "p_logging_interval")?;
    let input = ports.multi_port("input").ok();
    Ok(SimulationComponent::from_signal(SignalLogger {
        output_file,
        row_wise: file_type == "plain_row_wise_csv",
        logging_interval,
        next_log_time: 0.0,
        rows: Vec::new(),
        input,
    }))
}
