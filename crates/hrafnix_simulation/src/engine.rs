//! Single-threaded fixed-step TLM simulation engine lifecycle (`initialize` -> `simulate` -> `finalize`).

use crate::plan::{ExecutionPlan, object_path};
use hrafnix_expression_engine::prelude::{ComputedItem, GlobalObjectComputedData};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_model_settings::{START_TIME_KEY, STOP_TIME_KEY, TIME_STEP_KEY};
use hrafnix_simulation_types::{NodeData, PortData, SimulationContext, SimulationModel};
use hrafnix_units::{UnitId, convert};
use std::ops::{Div, Mul, Sub};

/// Largest supported step count (2^53); beyond this, step indices and times lose `f64` precision.
const MAX_STEPS: u64 = 1 << 53;

/// Relative tolerance matching `approx_le` in `MODEL_GLOBAL_SETTINGS_CONSTRAINTS`.
#[allow(clippy::float_arithmetic)]
const DURATION_BOUNDARY_TOLERANCE: f64 = f64::EPSILON * 100.0;

/// Timing configuration derived from a model's canonical global settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimulationConfig {
    /// Simulation start time in seconds.
    start_time: f64,
    /// Simulation stop time in seconds.
    stop_time: f64,
    /// Fixed simulation time step in seconds.
    time_step: f64,
    /// Number of fixed steps required to reach or pass `stop_time`.
    num_steps: usize,
}

impl SimulationConfig {
    /// Derives and validates a [`SimulationConfig`] from `model.global_settings()`.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if canonical timing settings are missing, invalid, or
    /// violate simulation timing constraints.
    pub fn from_model(model: &SimulationModel) -> Result<Self, MessageCollector> {
        Self::from_global_settings(model.global_settings())
    }

    /// Derives and validates a [`SimulationConfig`] from evaluated canonical model global
    /// settings (`g_start_time`, `g_stop_time`, `g_time_step`).
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if any canonical timing setting is missing, non-numeric or
    /// incompatible with seconds, non-finite, `start_time < 0.0`, `time_step <= 0.0`,
    /// `start_time >= stop_time`, `time_step` exceeds `stop_time - start_time`, or the run
    /// would require more steps than supported or cannot produce finite, advancing timestamps.
    pub fn from_global_settings(
        settings: &GlobalObjectComputedData,
    ) -> Result<Self, MessageCollector> {
        let mut errors = MessageCollector::new();

        let start_time = extract_time_seconds(settings, START_TIME_KEY, &mut errors);
        let stop_time = extract_time_seconds(settings, STOP_TIME_KEY, &mut errors);
        let time_step = extract_time_seconds(settings, TIME_STEP_KEY, &mut errors);

        let (Some(start_time), Some(stop_time), Some(time_step)) =
            (start_time, stop_time, time_step)
        else {
            return Err(errors);
        };

        if !start_time.is_finite() || !stop_time.is_finite() || !time_step.is_finite() {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Constraint,
                    "simulation_config_non_finite",
                )
                .build(),
            );
        } else {
            if start_time < 0.0 {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Constraint,
                        "simulation_config_invalid_start_time",
                    )
                    .with_param("start_time", start_time.to_string())
                    .build(),
                );
            }
            if time_step <= 0.0 {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Constraint,
                        "simulation_config_invalid_time_step",
                    )
                    .with_param("time_step", time_step.to_string())
                    .build(),
                );
            }
            if start_time >= stop_time {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Constraint,
                        "model_settings_start_time_not_before_stop_time",
                    )
                    .build(),
                );
            } else if time_step > 0.0 {
                let duration = stop_time.sub(start_time);
                if !approx_le(time_step, duration) {
                    errors.push(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Constraint,
                            "model_settings_time_step_exceeds_duration",
                        )
                        .build(),
                    );
                }
            }
        }

        if errors.has_errors() {
            return Err(errors);
        }

        let max_steps = usize::try_from(MAX_STEPS).unwrap_or(usize::MAX);
        let Some(num_steps) = step_count(start_time, stop_time, time_step, max_steps) else {
            let estimated_steps = stop_time.sub(start_time).div(time_step).ceil();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Constraint,
                    "simulation_config_too_many_steps",
                )
                .with_param("steps", estimated_steps.to_string())
                .with_param("max_steps", max_steps.to_string())
                .build(),
            );
            return Err(errors);
        };

        let config = Self {
            start_time,
            stop_time,
            time_step,
            num_steps,
        };
        if !config.has_representable_timestamps() {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Constraint,
                    "simulation_config_unrepresentable_timestamps",
                )
                .build(),
            );
            return Err(errors);
        }

        Ok(config)
    }

    /// Returns the simulation start time in seconds.
    #[must_use]
    pub const fn start_time(&self) -> f64 {
        self.start_time
    }

    /// Returns the simulation stop time in seconds.
    #[must_use]
    pub const fn stop_time(&self) -> f64 {
        self.stop_time
    }

    /// Returns the fixed simulation time step in seconds.
    #[must_use]
    pub const fn time_step(&self) -> f64 {
        self.time_step
    }

    /// Returns the number of fixed time steps from `start_time` to `stop_time`.
    ///
    /// The run stops on the first fixed step whose timestamp is at or past `stop_time`, within
    /// the same rounding tolerance as the model settings constraints.
    #[must_use]
    pub const fn num_steps(&self) -> usize {
        self.num_steps
    }

    /// Computes the simulation time at 1-based `step` without cumulative addition drift.
    #[must_use]
    pub fn time_at_step(&self, step: usize) -> f64 {
        fixed_step_time(self.start_time, self.time_step, step)
    }

    /// Checks that every fixed-step timestamp over the run is finite and strictly increasing.
    ///
    /// Rounding is monotone, so two timestamps can only collide when both round to the same
    /// float. Steps are therefore analysed one binade (floats sharing an exponent) at a time,
    /// costing `O(binades * log(num_steps))` instead of enumerating every step.
    fn has_representable_timestamps(&self) -> bool {
        if !self.time_at_step(self.num_steps).is_finite() {
            return false;
        }

        let mut first = 0;
        while first < self.num_steps {
            let (spacing, upper) = binade_of(self.time_at_step(first));

            // Last step whose timestamp still lies in this binade.
            let mut last = first;
            let mut high = self.num_steps;
            while last < high {
                let middle = last.midpoint(high).saturating_add(1);
                if self.time_at_step(middle) < upper {
                    last = middle;
                } else {
                    high = middle.saturating_sub(1);
                }
            }

            // Every rounding cell in the binade is at most `spacing` wide, so a larger step
            // always moves to a new float.
            if self.time_step <= spacing && !self.binade_steps_advance(first, last) {
                return false;
            }
            first = last.saturating_add(1);
        }
        true
    }

    /// Checks that steps `first..=last`, whose timestamps share a binade with float spacing
    /// `>= time_step`, round to strictly increasing timestamps.
    fn binade_steps_advance(&self, first: usize, last: usize) -> bool {
        // With `time_step` equal to the spacing, an unaligned grid landing exactly on rounding
        // ties alternates between repeated and skipped floats; one of any two consecutive
        // pairs repeats.
        for step in first.saturating_add(1)..=last.min(first.saturating_add(2)) {
            if self.time_at_step(step) <= self.time_at_step(step.saturating_sub(1)) {
                return false;
            }
        }

        // Otherwise each step advances by at most one float in the binade (whose bit patterns
        // are consecutive integers), so the timestamps are strictly increasing exactly when
        // the float count spanned matches the step count.
        let floats_spanned = self
            .time_at_step(last)
            .to_bits()
            .saturating_sub(self.time_at_step(first).to_bits());
        u64::try_from(last.saturating_sub(first)).is_ok_and(|steps| floats_spanned >= steps)
    }
}

/// Returns the float spacing within the binade containing non-negative `time` and the binade's
/// exclusive upper bound. Zero and subnormals share the minimum spacing up to `f64::MIN_POSITIVE`.
fn binade_of(time: f64) -> (f64, f64) {
    if time < f64::MIN_POSITIVE {
        return (f64::from_bits(1), f64::MIN_POSITIVE);
    }
    let lower = f64::from_bits(time.to_bits() & 0x7FF0_0000_0000_0000);
    (lower.mul(f64::EPSILON), lower.mul(2.0))
}

/// Extracts a time setting in seconds from evaluated model global settings.
fn extract_time_seconds(
    settings: &GlobalObjectComputedData,
    key: &str,
    errors: &mut MessageCollector,
) -> Option<f64> {
    let Some(item) = settings.get(key) else {
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Constraint,
                "simulation_config_missing_setting",
            )
            .with_param("setting", key)
            .build(),
        );
        return None;
    };

    match *item {
        ComputedItem::Float(value) => Some(value),
        ComputedItem::FloatWithUnit { value, unit } => {
            if let Ok(seconds) = convert(value, unit, UnitId::Time_Second) {
                Some(seconds)
            } else {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Constraint,
                        "simulation_config_invalid_setting",
                    )
                    .with_param("setting", key)
                    .build(),
                );
                None
            }
        }
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Constraint,
                    "simulation_config_invalid_setting",
                )
                .with_param("setting", key)
                .build(),
            );
            None
        }
    }
}

/// Compares `left <= right` with the same scale-based relative tolerance as `approx_le`.
fn approx_le(left: f64, right: f64) -> bool {
    if left <= right {
        return true;
    }
    let diff = left.sub(right);
    if !diff.is_finite() {
        return false;
    }
    let tolerance = left.abs().max(right.abs()).mul(DURATION_BOUNDARY_TOLERANCE);
    diff <= tolerance
}

/// Finds the first fixed step that reaches the stop time using the engine's timestamp arithmetic.
///
/// A timestamp within the `approx_le` tolerance (capped at half a step) below `stop_time` counts
/// as reaching it, so rounding (for example `30 * 0.03 < 0.9`) never adds an extra step.
fn step_count(start_time: f64, stop_time: f64, time_step: f64, max_steps: usize) -> Option<usize> {
    let reaches_stop = |step| {
        reaches_stop_time(
            fixed_step_time(start_time, time_step, step),
            stop_time,
            time_step,
        )
    };
    if !reaches_stop(max_steps) {
        return None;
    }
    let mut first = 1;
    let mut last = max_steps;
    while first < last {
        let middle = first.midpoint(last);
        if reaches_stop(middle) {
            last = middle;
        } else {
            first = middle.saturating_add(1);
        }
    }
    Some(first)
}

/// Returns whether `time` is at or past `stop_time`, allowing the `approx_le` rounding tolerance
/// but never more than half a step, so large timestamps cannot skip a real step.
fn reaches_stop_time(time: f64, stop_time: f64, time_step: f64) -> bool {
    if time >= stop_time {
        return true;
    }
    let tolerance = stop_time
        .abs()
        .mul(DURATION_BOUNDARY_TOLERANCE)
        .min(time_step.mul(0.5));
    stop_time.sub(time) <= tolerance
}

/// Rounds the fixed-step timestamp once, without cumulative addition drift.
#[allow(clippy::as_conversions, clippy::cast_precision_loss)]
fn fixed_step_time(start_time: f64, time_step: f64, step: usize) -> f64 {
    (step as f64).mul_add(time_step, start_time)
}

/// Summary returned after a completed simulation run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimulationSummary {
    /// Total number of time steps executed.
    steps_completed: usize,
    /// Final simulation time reached in seconds.
    final_time: f64,
}

impl SimulationSummary {
    /// Returns the number of time steps executed.
    #[must_use]
    pub const fn steps_completed(&self) -> usize {
        self.steps_completed
    }

    /// Returns the final simulation time reached in seconds.
    #[must_use]
    pub const fn final_time(&self) -> f64 {
        self.final_time
    }
}

/// Pluggable output sink receiving node snapshots during a simulation run.
///
/// Implementations (such as a chunked Zarr writer or an in-memory recorder) initialize their
/// storage schema on [`Self::on_initialize`], record each step on [`Self::on_step`], and flush
/// any buffered chunks on [`Self::on_finalize`].
pub trait SimulationOutputSink {
    /// Called once after all components initialize at `config.start_time()`.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if output storage fails to initialize.
    fn on_initialize(
        &mut self,
        model: &SimulationModel,
        plan: &ExecutionPlan,
        config: &SimulationConfig,
        nodes: &[NodeData],
    ) -> Result<(), MessageCollector>;

    /// Called once after each completed time step (`step` is 1-based).
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if recording or flushing the step fails.
    fn on_step(
        &mut self,
        step: usize,
        time: f64,
        nodes: &[NodeData],
    ) -> Result<(), MessageCollector>;

    /// Called once during finalization (including after an early abort) to flush remaining data.
    ///
    /// This is also called when component initialization failed and [`Self::on_initialize`] was
    /// never invoked.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if final flushing fails.
    fn on_finalize(&mut self, steps_completed: usize) -> Result<(), MessageCollector>;
}

/// Output sink that discards all simulation samples.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopOutputSink;

impl SimulationOutputSink for NoopOutputSink {
    fn on_initialize(
        &mut self,
        _model: &SimulationModel,
        _plan: &ExecutionPlan,
        _config: &SimulationConfig,
        _nodes: &[NodeData],
    ) -> Result<(), MessageCollector> {
        Ok(())
    }

    fn on_step(
        &mut self,
        _step: usize,
        _time: f64,
        _nodes: &[NodeData],
    ) -> Result<(), MessageCollector> {
        Ok(())
    }

    fn on_finalize(&mut self, _steps_completed: usize) -> Result<(), MessageCollector> {
        Ok(())
    }
}

/// Single-threaded fixed-step TLM simulation engine.
#[derive(Debug, Default, Clone, Copy)]
pub struct SimulationEngine;

impl SimulationEngine {
    /// Derives timing configuration from `model.global_settings()`, validates `model` and builds
    /// its [`ExecutionPlan`], initializes all components and `sink`, runs the fixed-step
    /// `Signal -> C -> Q -> PetriNet` TLM loop, and always
    /// finalizes `sink` and every successfully initialized component.
    ///
    /// Loop-breaking components receive `update_state` after initialization and after every
    /// step. Initialization and stepping stop at the first component failure.
    ///
    /// Signal components run before C, Q, and Petri-net components, so a signal input driven by
    /// one of those components reads the previous step's value (an implicit one-step delay).
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if configuration, planning, initialization, stepping,
    /// finalization, or output recording fails.
    pub fn run(
        model: &mut SimulationModel,
        sink: &mut dyn SimulationOutputSink,
    ) -> Result<SimulationSummary, MessageCollector> {
        let config = SimulationConfig::from_model(model)?;
        let plan = ExecutionPlan::build(model)?;
        let mut nodes: Vec<NodeData> = model
            .nodes()
            .iter()
            .map(|node| node.kind().default_data())
            .collect();

        let mut diagnostics = MessageCollector::new();
        let init_context = SimulationContext::new(
            config.start_time(),
            config.time_step(),
            config.start_time(),
            config.stop_time(),
        );

        let (initialized, init_ok) = run_components(
            model,
            &plan,
            execution_order(&plan),
            &init_context,
            &mut nodes,
            ComponentCall::Initialize,
            &mut diagnostics,
        );

        let init_ok = init_ok
            && run_components(
                model,
                &plan,
                plan.loop_breaking_components(),
                &init_context,
                &mut nodes,
                ComponentCall::UpdateState,
                &mut diagnostics,
            )
            .1;

        let mut had_error = !init_ok;
        if !had_error && let Err(sink_errors) = sink.on_initialize(model, &plan, &config, &nodes) {
            had_error = true;
            diagnostics.extend(sink_errors);
        }

        let mut steps_completed: usize = 0;
        let mut final_time = config.start_time();

        if !had_error && !diagnostics.has_errors() {
            let num_steps = config.num_steps();
            for step in 1..=num_steps {
                let time = config.time_at_step(step);
                let step_context = SimulationContext::new(
                    time,
                    config.time_step(),
                    config.start_time(),
                    config.stop_time(),
                );

                let (_, step_ok) = run_components(
                    model,
                    &plan,
                    execution_order(&plan),
                    &step_context,
                    &mut nodes,
                    ComponentCall::Step,
                    &mut diagnostics,
                );
                let step_ok = step_ok
                    && run_components(
                        model,
                        &plan,
                        plan.loop_breaking_components(),
                        &step_context,
                        &mut nodes,
                        ComponentCall::UpdateState,
                        &mut diagnostics,
                    )
                    .1;
                if !step_ok {
                    had_error = true;
                    break;
                }

                steps_completed = step;
                final_time = time;

                if let Err(sink_errors) = sink.on_step(step, time, &nodes) {
                    had_error = true;
                    diagnostics.extend(sink_errors);
                    break;
                }
            }
        }

        let finalize_context = SimulationContext::new(
            final_time,
            config.time_step(),
            config.start_time(),
            config.stop_time(),
        );
        let (_, finalize_ok) = run_components(
            model,
            &plan,
            execution_order(&plan).take(initialized),
            &finalize_context,
            &mut nodes,
            ComponentCall::Finalize,
            &mut diagnostics,
        );
        if !finalize_ok {
            had_error = true;
        }

        if let Err(sink_errors) = sink.on_finalize(steps_completed) {
            had_error = true;
            diagnostics.extend(sink_errors);
        }

        if had_error || diagnostics.has_errors() {
            return Err(diagnostics);
        }

        Ok(SimulationSummary {
            steps_completed,
            final_time,
        })
    }
}

/// Component lifecycle call dispatched by [`run_components`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ComponentCall {
    /// Component initialization before stepping.
    Initialize,
    /// Single fixed-step advancement.
    Step,
    /// Loop-breaker state update after initialization and after every component completes a step.
    UpdateState,
    /// Component cleanup after stepping or early abort.
    Finalize,
}

/// Returns all planned components in `Signal -> C -> Q -> PetriNet` execution order.
fn execution_order(plan: &ExecutionPlan) -> impl Iterator<Item = &hrafnix_keys::ComponentPath> {
    plan.signal_components()
        .iter()
        .chain(plan.c_components())
        .chain(plan.q_components())
        .chain(plan.petri_net_components())
}

/// Executes `call` on each component in `paths` order.
///
/// Every call except [`ComponentCall::Finalize`] stops at the first failure, so later components
/// never consume invalid data. Finalization runs on every component and collects all errors.
///
/// Returns the number of leading components that completed successfully and whether every
/// executed call succeeded.
fn run_components<'a>(
    model: &mut SimulationModel,
    plan: &ExecutionPlan,
    paths: impl IntoIterator<Item = &'a hrafnix_keys::ComponentPath>,
    context: &SimulationContext,
    nodes: &mut [NodeData],
    call: ComponentCall,
    diagnostics: &mut MessageCollector,
) -> (usize, bool) {
    let mut completed: usize = 0;
    let mut all_ok = true;
    for path in paths {
        let (Some(bindings), Some(component)) =
            (plan.port_bindings().get(path), model.component_mut(path))
        else {
            debug_assert!(
                false,
                "planned component {path:?} has no component or bindings"
            );
            continue;
        };

        let mut ports = PortData::new(bindings, nodes);
        let result = match call {
            ComponentCall::Initialize => component.initialize(context, &mut ports),
            ComponentCall::Step => component.simulate_one_timestep(context, &mut ports),
            ComponentCall::UpdateState => component.update_state(context, &mut ports),
            ComponentCall::Finalize => component.finalize(context, &mut ports),
        };

        match result {
            Ok(()) if all_ok => completed = completed.saturating_add(1),
            Ok(()) => {}
            Err(errors) => {
                all_ok = false;
                diagnostics.extend_with_object_path_prefix(&object_path(path), errors);
                if call != ComponentCall::Finalize {
                    break;
                }
            }
        }
    }

    (completed, all_ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_datastore::editable::ItemEditable;
    use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
    use hrafnix_expression_engine::prelude::{ExpressionEngine, GlobalObjectInputData};
    use hrafnix_keys::{ComponentKey, ComponentPath, PortKey};
    use hrafnix_model_settings::default_model_global_settings;
    use hrafnix_simulation_types::{
        CComponent, ComponentPortBindings, NodeKind, PortHandle, QComponent, SignalComponent,
        SimulationComponent, SimulationEndpoint, SimulationNode,
    };
    use std::sync::{Arc, Mutex};

    fn evaluated_globals(start: &str, stop: &str, time_step: &str) -> GlobalObjectComputedData {
        let mut settings = default_model_global_settings().thaw();
        for (key, value) in [
            (START_TIME_KEY, start),
            (STOP_TIME_KEY, stop),
            (TIME_STEP_KEY, time_step),
        ] {
            settings
                .edit_item(key, |item| {
                    let ItemEditable::NumberWithUnits(number) = item else {
                        panic!("expected number with units");
                    };
                    number.set(value);
                    Ok(())
                })
                .unwrap();
        }
        let mut engine = ExpressionEngine::new();
        drop(engine.evaluate_globals(&GlobalObjectInputData::new(&settings.freeze())));
        engine.globals().clone()
    }

    #[derive(Debug)]
    struct ConstantSource {
        value: f64,
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for ConstantSource {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let out = ports.port("out")?;
            self.out_port = Some(out);
            ports.set_signal_scalar(out, self.value)?;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            ports.set_signal_scalar(self.out_port.unwrap(), self.value)?;
            Ok(())
        }
    }

    #[derive(Debug)]
    struct GainBlock {
        gain: f64,
        in_port: Option<PortHandle>,
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for GainBlock {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let in_port = ports.port("in")?;
            let out_port = ports.port("out")?;
            self.in_port = Some(in_port);
            self.out_port = Some(out_port);
            let value = ports.signal_scalar(in_port)?;
            ports.set_signal_scalar(out_port, value * self.gain)?;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let value = ports.signal_scalar(self.in_port.unwrap())?;
            ports.set_signal_scalar(self.out_port.unwrap(), value * self.gain)?;
            Ok(())
        }
    }

    /// Minimal TLM C-type volume that emits a constant pressure wave `c = target_pressure`, `Zc`.
    #[derive(Debug)]
    struct PressureWaveSource {
        pressure: f64,
        zc: f64,
        p1: Option<PortHandle>,
    }

    impl CComponent for PressureWaveSource {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let p1 = ports.port("p1")?;
            self.p1 = Some(p1);
            let node = ports.hydraulic_mut(p1)?;
            node.wave_variable = self.pressure;
            node.char_impedance = self.zc;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let node = ports.hydraulic_mut(self.p1.unwrap())?;
            node.wave_variable = self.pressure;
            node.char_impedance = self.zc;
            Ok(())
        }
    }

    /// Minimal TLM Q-type linear orifice: `q = c / (R + Zc)`, `p = c - Zc * q`.
    #[derive(Debug)]
    struct LinearOrifice {
        resistance: f64,
        p1: Option<PortHandle>,
        finalized: Arc<Mutex<bool>>,
    }

    impl QComponent for LinearOrifice {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.p1 = Some(ports.port("p1")?);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let node = ports.hydraulic_mut(self.p1.unwrap())?;
            let q = node.wave_variable / (self.resistance + node.char_impedance);
            node.flow = q;
            node.pressure = node.wave_variable - node.char_impedance * q;
            Ok(())
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            *self.finalized.lock().unwrap() = true;
            Ok(())
        }
    }

    #[derive(Debug, Default)]
    struct RecordingSink {
        times: Vec<f64>,
        signal_outputs: Vec<f64>,
        hydraulic_flows: Vec<f64>,
        finalized_steps: Option<usize>,
    }

    impl SimulationOutputSink for RecordingSink {
        fn on_initialize(
            &mut self,
            _model: &SimulationModel,
            _plan: &ExecutionPlan,
            config: &SimulationConfig,
            nodes: &[NodeData],
        ) -> Result<(), MessageCollector> {
            self.times.push(config.start_time());
            if let NodeData::SignalScalar(v) = nodes[1] {
                self.signal_outputs.push(v);
            }
            if let NodeData::Hydraulic(ref h) = nodes[2] {
                self.hydraulic_flows.push(h.flow);
            }
            Ok(())
        }

        fn on_step(
            &mut self,
            _step: usize,
            time: f64,
            nodes: &[NodeData],
        ) -> Result<(), MessageCollector> {
            self.times.push(time);
            if let NodeData::SignalScalar(v) = nodes[1] {
                self.signal_outputs.push(v);
            }
            if let NodeData::Hydraulic(ref h) = nodes[2] {
                self.hydraulic_flows.push(h.flow);
            }
            Ok(())
        }

        fn on_finalize(&mut self, steps_completed: usize) -> Result<(), MessageCollector> {
            self.finalized_steps = Some(steps_completed);
            Ok(())
        }
    }

    fn path(name: &str) -> ComponentPath {
        ComponentPath::new(ComponentKey::new(name.into()).unwrap())
    }

    fn port(name: &str) -> PortKey {
        PortKey::new(name.into()).unwrap()
    }

    #[test]
    fn runs_signal_and_tlm_c_q_loop_and_records_outputs() {
        let globals = evaluated_globals("0.0", "0.005", "0.001");
        let src = path("source");
        let gain = path("gain");
        let vol = path("volume");
        let orifice = path("orifice");
        let orifice_finalized = Arc::new(Mutex::new(false));

        let mut components = std::collections::BTreeMap::new();
        components.insert(
            src.clone(),
            SimulationComponent::from_signal(ConstantSource {
                value: 3.0,
                out_port: None,
            }),
        );
        components.insert(
            gain.clone(),
            SimulationComponent::from_signal(GainBlock {
                gain: 4.0,
                in_port: None,
                out_port: None,
            }),
        );
        components.insert(
            vol.clone(),
            SimulationComponent::from_c(PressureWaveSource {
                pressure: 200_000.0,
                zc: 1_000.0,
                p1: None,
            }),
        );
        components.insert(
            orifice.clone(),
            SimulationComponent::from_q(LinearOrifice {
                resistance: 9_000.0,
                p1: None,
                finalized: Arc::clone(&orifice_finalized),
            }),
        );

        let nodes = vec![
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![
                    SimulationEndpoint::new(
                        src,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    ),
                    SimulationEndpoint::new(
                        gain.clone(),
                        port("in"),
                        None,
                        PortType::Input(SignalKind::Scalar),
                    ),
                ],
            ),
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    gain,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            ),
            SimulationNode::new(
                NodeKind::Power(PowerKind::Hydraulic),
                vec![
                    SimulationEndpoint::new(
                        vol,
                        port("p1"),
                        None,
                        PortType::Power(PowerKind::Hydraulic, PortCausality::C),
                    ),
                    SimulationEndpoint::new(
                        orifice,
                        port("p1"),
                        None,
                        PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                    ),
                ],
            ),
        ];

        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model =
            SimulationModel::new("TLM Test".into(), globals, components, nodes, port_bindings);
        let mut sink = RecordingSink::default();

        let summary = SimulationEngine::run(&mut model, &mut sink).unwrap();
        assert_eq!(summary.steps_completed(), 5);
        assert!((summary.final_time() - 0.005).abs() < 1e-12);
        assert!(*orifice_finalized.lock().unwrap());
        assert_eq!(sink.finalized_steps, Some(5));
        assert_eq!(sink.times.len(), 6);
        assert_eq!(sink.signal_outputs, vec![12.0; 6]);
        // At t=0 flow is 0.0; on each step q = 200_000 / (9_000 + 1_000) = 20.0.
        assert_eq!(sink.hydraulic_flows[0], 0.0);
        for &flow in &sink.hydraulic_flows[1..] {
            assert!((flow - 20.0).abs() < 1e-12);
        }
    }

    #[test]
    fn config_derives_from_canonical_model_settings_and_converts_units() {
        let mut settings = default_model_global_settings().thaw();
        settings
            .edit_item(STOP_TIME_KEY, |item| {
                let ItemEditable::NumberWithUnits(number) = item else {
                    panic!("expected number with units");
                };
                number.set("500.0");
                number.set_units(UnitId::Time_Millisecond.string_id());
                Ok(())
            })
            .unwrap();
        settings
            .edit_item(TIME_STEP_KEY, |item| {
                let ItemEditable::NumberWithUnits(number) = item else {
                    panic!("expected number with units");
                };
                number.set("100.0");
                number.set_units(UnitId::Time_Millisecond.string_id());
                Ok(())
            })
            .unwrap();
        let mut engine = ExpressionEngine::new();
        let messages = engine.evaluate_globals(&GlobalObjectInputData::new(&settings.freeze()));
        assert!(messages.is_empty(), "{messages:?}");

        let config = SimulationConfig::from_global_settings(engine.globals()).unwrap();
        assert!((config.start_time() - 0.0).abs() < 1e-12);
        assert!((config.stop_time() - 0.5).abs() < 1e-12);
        assert!((config.time_step() - 0.1).abs() < 1e-12);
        assert_eq!(config.num_steps(), 5);
    }

    #[test]
    fn config_rejects_missing_and_invalid_model_settings() {
        let empty = ExpressionEngine::new();
        let missing = SimulationConfig::from_global_settings(empty.globals()).unwrap_err();
        let missing_keys: Vec<&str> = missing
            .iter()
            .map(|msg| msg.translate_data().message_key().as_str())
            .collect();
        assert_eq!(missing_keys, vec!["simulation_config_missing_setting"; 3]);

        let equal_bounds =
            SimulationConfig::from_global_settings(&evaluated_globals("1.0", "1.0", "0.1"))
                .unwrap_err();
        assert_eq!(
            equal_bounds
                .iter()
                .next()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "model_settings_start_time_not_before_stop_time"
        );

        let exceeds_duration =
            SimulationConfig::from_global_settings(&evaluated_globals("2.0", "3.0", "1.5"))
                .unwrap_err();
        assert_eq!(
            exceeds_duration
                .iter()
                .next()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "model_settings_time_step_exceeds_duration"
        );

        let too_many =
            SimulationConfig::from_global_settings(&evaluated_globals("0.0", "1.0e10", "1.0e-10"))
                .unwrap_err();
        assert_eq!(
            too_many
                .iter()
                .next()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "simulation_config_too_many_steps"
        );
    }

    #[test]
    fn config_stops_on_first_step_at_or_past_stop_time() {
        let partial =
            SimulationConfig::from_global_settings(&evaluated_globals("0.0", "1.0", "0.4"))
                .unwrap();
        assert_eq!(partial.num_steps(), 3);
        assert!((partial.time_at_step(3) - 1.2).abs() < 1e-12);

        let near_boundary = SimulationConfig::from_global_settings(&evaluated_globals(
            "0.0",
            "1000000.0004",
            "1.0",
        ))
        .unwrap();
        assert_eq!(near_boundary.num_steps(), 1_000_001);
        assert!(near_boundary.time_at_step(1_000_000) < near_boundary.stop_time());
        assert!(near_boundary.time_at_step(1_000_001) >= near_boundary.stop_time());

        // The fifth reported timestamp reaches the stop time without an extra step.
        assert_eq!(
            SimulationConfig::from_global_settings(&evaluated_globals("0.0", "0.005", "0.001"))
                .unwrap()
                .num_steps(),
            5
        );

        // `30 * 0.03` rounds just below `0.9`; tolerance prevents a 31st step.
        let rounded_below =
            SimulationConfig::from_global_settings(&evaluated_globals("0.0", "0.9", "0.03"))
                .unwrap();
        assert_eq!(rounded_below.num_steps(), 30);
        assert!(rounded_below.time_at_step(29) < rounded_below.time_at_step(30));

        // Boundary tolerance matching MODEL_GLOBAL_SETTINGS_CONSTRAINTS (`0.2..0.3`, `dt = 0.1`).
        assert_eq!(
            SimulationConfig::from_global_settings(&evaluated_globals("0.2", "0.3", "0.1"))
                .unwrap()
                .num_steps(),
            1
        );

        // Small positive durations must never round down to 0 steps.
        assert_eq!(step_count(0.0, 1.0e-12, 1.0, 10), Some(1));
    }

    #[test]
    fn config_rejects_overflow_and_timestamp_precision_loss() {
        for (start, stop, step) in [
            ("0.0", "1.7e308", "1.0e308"),
            ("9007199254740992.0", "9007199254740996.0", "1.0"),
            // The first steps advance, but later ties repeat a timestamp.
            ("9007199254740991.0", "9007199254741000.0", "2.0"),
        ] {
            let errors =
                SimulationConfig::from_global_settings(&evaluated_globals(start, stop, step))
                    .unwrap_err();
            assert_eq!(
                errors
                    .first()
                    .unwrap()
                    .translate_data()
                    .message_key()
                    .as_str(),
                "simulation_config_unrepresentable_timestamps",
                "{start}..{stop} with step {step}"
            );
        }

        // A step exactly matching the spacing is valid on an aligned grid.
        let aligned = SimulationConfig::from_global_settings(&evaluated_globals(
            "9007199254740992.0",
            "9007199254741000.0",
            "2.0",
        ))
        .unwrap();
        assert_eq!(aligned.num_steps(), 4);
        assert!(
            (1..=aligned.num_steps())
                .all(|step| aligned.time_at_step(step) > aligned.time_at_step(step - 1))
        );

        // A step equal to the spacing over a long run is validated without enumerating steps.
        let long_run = SimulationConfig::from_global_settings(&evaluated_globals(
            "0.1",
            "1.5",
            "2.220446049250313e-16",
        ))
        .unwrap();
        assert_eq!(long_run.num_steps(), 6_305_039_478_318_694);

        // A step below the timestamp spacing is valid when each rounded timestamp still advances.
        let sub_spacing = SimulationConfig::from_global_settings(&evaluated_globals(
            "1.0",
            "1.0000000000000007",
            "2e-16",
        ))
        .unwrap();
        assert_eq!(sub_spacing.num_steps(), 3);
        assert!(
            (1..=sub_spacing.num_steps())
                .all(|step| sub_spacing.time_at_step(step) > sub_spacing.time_at_step(step - 1))
        );
    }

    #[derive(Debug)]
    struct FailingSignal {
        fail_on_init: bool,
        fail_on_step: Option<usize>,
        step_counter: usize,
        finalized: Arc<Mutex<bool>>,
    }

    impl SignalComponent for FailingSignal {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            if self.fail_on_init {
                return Err(MessageCollector::new());
            }
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.step_counter += 1;
            if self.fail_on_step == Some(self.step_counter) {
                return Err(MessageCollector::new());
            }
            Ok(())
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            *self.finalized.lock().unwrap() = true;
            Ok(())
        }
    }

    #[derive(Debug, Default)]
    struct LifecycleSink {
        initialized: bool,
        steps_recorded: usize,
        finalized_steps: Option<usize>,
    }

    impl SimulationOutputSink for LifecycleSink {
        fn on_initialize(
            &mut self,
            _model: &SimulationModel,
            _plan: &ExecutionPlan,
            _config: &SimulationConfig,
            _nodes: &[NodeData],
        ) -> Result<(), MessageCollector> {
            self.initialized = true;
            Ok(())
        }

        fn on_step(
            &mut self,
            _step: usize,
            _time: f64,
            _nodes: &[NodeData],
        ) -> Result<(), MessageCollector> {
            self.steps_recorded += 1;
            Ok(())
        }

        fn on_finalize(&mut self, steps_completed: usize) -> Result<(), MessageCollector> {
            self.finalized_steps = Some(steps_completed);
            Ok(())
        }
    }

    #[test]
    fn early_abort_skips_unreached_work_and_finalizes_initialized_components() {
        let globals = evaluated_globals("0.0", "0.005", "0.001");

        // Init failure: must skip `sink.on_initialize`, stepping, and later components; still
        // finalize the sink and components that initialized successfully.
        let finalized_good = Arc::new(Mutex::new(false));
        let finalized_init = Arc::new(Mutex::new(false));
        let finalized_after = Arc::new(Mutex::new(false));
        let mut init_components = std::collections::BTreeMap::new();
        for (name, fail_on_init, finalized) in [
            ("agood", false, &finalized_good),
            ("bbadinit", true, &finalized_init),
            ("cafter", false, &finalized_after),
        ] {
            init_components.insert(
                path(name),
                SimulationComponent::from_signal(FailingSignal {
                    fail_on_init,
                    fail_on_step: None,
                    step_counter: 0,
                    finalized: Arc::clone(finalized),
                }),
            );
        }
        let mut init_model = SimulationModel::new(
            "Init Fail".into(),
            globals.clone(),
            init_components,
            Vec::new(),
            std::collections::BTreeMap::new(),
        );
        let mut init_sink = LifecycleSink::default();
        assert!(SimulationEngine::run(&mut init_model, &mut init_sink).is_err());
        assert!(!init_sink.initialized);
        assert_eq!(init_sink.steps_recorded, 0);
        assert_eq!(init_sink.finalized_steps, Some(0));
        assert!(*finalized_good.lock().unwrap());
        assert!(!*finalized_init.lock().unwrap());
        assert!(!*finalized_after.lock().unwrap());

        // Step failure on step 3: completes 2 steps, aborts, still finalizes component & sink.
        let finalized_step = Arc::new(Mutex::new(false));
        let mut step_components = std::collections::BTreeMap::new();
        step_components.insert(
            path("bad_step"),
            SimulationComponent::from_signal(FailingSignal {
                fail_on_init: false,
                fail_on_step: Some(3),
                step_counter: 0,
                finalized: Arc::clone(&finalized_step),
            }),
        );
        let mut step_model = SimulationModel::new(
            "Step Fail".into(),
            globals,
            step_components,
            Vec::new(),
            std::collections::BTreeMap::new(),
        );
        let mut step_sink = LifecycleSink::default();
        assert!(SimulationEngine::run(&mut step_model, &mut step_sink).is_err());
        assert!(step_sink.initialized);
        assert_eq!(step_sink.steps_recorded, 2);
        assert_eq!(step_sink.finalized_steps, Some(2));
        assert!(*finalized_step.lock().unwrap());
    }

    /// Two-phase unit delay: outputs stored state, then stores the current input.
    #[derive(Debug)]
    struct UnitDelay {
        state: f64,
        in_port: Option<PortHandle>,
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for UnitDelay {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let out_port = ports.port("out")?;
            self.in_port = Some(ports.port("in")?);
            self.out_port = Some(out_port);
            ports.set_signal_scalar(out_port, self.state)?;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            ports.set_signal_scalar(self.out_port.unwrap(), self.state)?;
            Ok(())
        }

        fn breaks_algebraic_loop(&self) -> bool {
            true
        }

        fn update_state(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.state = ports.signal_scalar(self.in_port.unwrap())?;
            Ok(())
        }
    }

    /// Signal source emitting `time + 1.0`.
    #[derive(Debug)]
    struct RampSource {
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for RampSource {
        fn initialize(
            &mut self,
            context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let out = ports.port("out")?;
            self.out_port = Some(out);
            ports.set_signal_scalar(out, context.time() + 1.0)?;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            ports.set_signal_scalar(self.out_port.unwrap(), context.time() + 1.0)?;
            Ok(())
        }
    }

    #[derive(Debug, Default)]
    struct ScalarRecorder {
        samples: Vec<Vec<f64>>,
    }

    impl ScalarRecorder {
        fn record(&mut self, nodes: &[NodeData]) {
            self.samples.push(
                nodes
                    .iter()
                    .map(|node| {
                        let NodeData::SignalScalar(value) = *node else {
                            panic!("expected scalar signal node");
                        };
                        value
                    })
                    .collect(),
            );
        }
    }

    impl SimulationOutputSink for ScalarRecorder {
        fn on_initialize(
            &mut self,
            _model: &SimulationModel,
            _plan: &ExecutionPlan,
            _config: &SimulationConfig,
            nodes: &[NodeData],
        ) -> Result<(), MessageCollector> {
            self.record(nodes);
            Ok(())
        }

        fn on_step(
            &mut self,
            _step: usize,
            _time: f64,
            nodes: &[NodeData],
        ) -> Result<(), MessageCollector> {
            self.record(nodes);
            Ok(())
        }

        fn on_finalize(&mut self, _steps_completed: usize) -> Result<(), MessageCollector> {
            Ok(())
        }
    }

    fn scalar_node(writer: &ComponentPath, reader: &ComponentPath) -> SimulationNode {
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![
                SimulationEndpoint::new(
                    writer.clone(),
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                ),
                SimulationEndpoint::new(
                    reader.clone(),
                    port("in"),
                    None,
                    PortType::Input(SignalKind::Scalar),
                ),
            ],
        )
    }

    fn delay(state: f64) -> SimulationComponent {
        SimulationComponent::from_signal(UnitDelay {
            state,
            in_port: None,
            out_port: None,
        })
    }

    fn run_scalar_model(
        components: Vec<(ComponentPath, SimulationComponent)>,
        nodes: Vec<SimulationNode>,
    ) -> Vec<Vec<f64>> {
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Delay Test".into(),
            evaluated_globals("0.0", "4.0", "1.0"),
            components.into_iter().collect(),
            nodes,
            port_bindings,
        );
        let mut sink = ScalarRecorder::default();
        SimulationEngine::run(&mut model, &mut sink).unwrap();
        sink.samples
    }

    #[test]
    fn unit_delays_delay_one_step_regardless_of_naming_including_delay_only_cycles() {
        // Upstream delay is named after the downstream one so path order opposes data flow.
        let source = path("source");
        let upstream = path("zdelay");
        let downstream = path("adelay");
        let chain = run_scalar_model(
            vec![
                (
                    source.clone(),
                    SimulationComponent::from_signal(RampSource { out_port: None }),
                ),
                (upstream.clone(), delay(0.0)),
                (downstream.clone(), delay(0.0)),
            ],
            vec![
                scalar_node(&source, &upstream),
                scalar_node(&upstream, &downstream),
                SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![SimulationEndpoint::new(
                        downstream,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    )],
                ),
            ],
        );
        // Source emits 1, 2, 3, ...; two chained delays output it two steps later.
        let delayed_twice: Vec<f64> = chain.iter().map(|nodes| nodes[2]).collect();
        assert_eq!(delayed_twice, vec![0.0, 0.0, 1.0, 2.0, 3.0]);

        let first = path("first");
        let second = path("second");
        let cycle = run_scalar_model(
            vec![(first.clone(), delay(1.0)), (second.clone(), delay(2.0))],
            vec![scalar_node(&first, &second), scalar_node(&second, &first)],
        );
        let first_outputs: Vec<f64> = cycle.iter().map(|nodes| nodes[0]).collect();
        assert_eq!(first_outputs, vec![1.0, 2.0, 1.0, 2.0, 1.0]);
    }
}
