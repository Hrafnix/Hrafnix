//! Fixed-step TLM simulation engine lifecycle (`initialize` -> `simulate` -> `finalize`).

use crate::plan::{ExecutionPlan, object_path};
use hrafnix_domain::port::PortCausality;
use hrafnix_expression_engine::prelude::{ComputedItem, GlobalObjectComputedData};
use hrafnix_keys::ComponentPath;
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_model_settings::{START_TIME_KEY, STOP_TIME_KEY, TIME_STEP_KEY};
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortBinding, NodeData, NodeId, PortData, SimulationComponent,
    SimulationContext, SimulationModel, SinglePortBinding,
};
use hrafnix_units::{UnitId, convert};
use std::collections::BTreeMap;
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

/// Execution options for a simulation run that are independent of the model's timing settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationOptions {
    /// Number of worker threads used for decoupled TLM `C` and `Q` phases
    /// (`0` = auto-select from model size and available CPU cores, `1` = sequential).
    num_threads: usize,
}

impl SimulationOptions {
    /// Creates options that auto-select the worker thread count.
    #[must_use]
    pub const fn new() -> Self {
        Self { num_threads: 0 }
    }

    /// Sets the number of worker threads for parallel TLM `C` and `Q` phases
    /// (`0` = auto-select based on model size and available CPU cores).
    #[must_use]
    pub const fn with_num_threads(mut self, num_threads: usize) -> Self {
        self.num_threads = num_threads;
        self
    }

    /// Returns the configured worker thread count (`0` = auto, `1` = sequential).
    #[must_use]
    pub const fn num_threads(&self) -> usize {
        self.num_threads
    }

    /// Resolves the effective worker thread count for `plan`.
    ///
    /// Explicit counts (`>= 1`) are returned as-is. When `num_threads == 0` (auto), small
    /// models run sequentially (`1` thread) to avoid per-step thread-sync overhead, while
    /// larger models scale up to available CPU cores.
    #[must_use]
    pub fn resolve_num_threads(&self, plan: &ExecutionPlan) -> usize {
        if self.num_threads > 0 {
            return self.num_threads;
        }
        let max_level = plan
            .c_levels()
            .iter()
            .chain(plan.q_levels())
            .map(Vec::len)
            .max()
            .unwrap_or(0);
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        suggest_num_threads(max_level, cores)
    }
}

/// Minimum decoupled `C`/`Q` bucket size before auto-threading spawns worker threads.
const AUTO_THREAD_MIN_BUCKET: usize = 16;
/// Target minimum components per worker thread when auto-selecting thread count.
const AUTO_THREAD_COMPONENTS_PER_WORKER: usize = 4;

/// Heuristic worker-thread suggestion for auto (`num_threads == 0`) thread selection.
#[must_use]
const fn suggest_num_threads(max_parallel_bucket: usize, available_cores: usize) -> usize {
    if available_cores <= 1 || max_parallel_bucket < AUTO_THREAD_MIN_BUCKET {
        return 1;
    }
    let scaled = max_parallel_bucket / AUTO_THREAD_COMPONENTS_PER_WORKER;
    if scaled > available_cores {
        available_cores
    } else {
        scaled
    }
}

impl Default for SimulationOptions {
    fn default() -> Self {
        Self::new()
    }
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

/// Fixed-step TLM simulation engine with optional parallel `C`/`Q` phases.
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
    /// TLM lifecycle hooks follow signal dependencies, while timesteps also honor inferred
    /// shared-node dependencies, regardless of the worker count.
    ///
    /// When the resolved worker thread count (see [`SimulationOptions::resolve_num_threads`]) is
    /// greater than one, the decoupled TLM `C` and `Q` buckets each step in parallel across
    /// worker threads. A level commits node writes in plan order, including writes made by the
    /// first component to return an error, as in sequential execution.
    /// Already-dispatched components later in that level may have advanced their private state,
    /// but their node writes are discarded (exclusively writable N-dimensional signal buffers are
    /// moved into workspaces for zero-copy in-place updates, and on failure both unexecuted and
    /// discarded already-dispatched tasks restore their pre-step buffer contents and width).
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if configuration, planning, initialization, stepping,
    /// worker creation, finalization, or output recording fails.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn run(
        model: &mut SimulationModel,
        options: &SimulationOptions,
        sink: &mut dyn SimulationOutputSink,
    ) -> Result<SimulationSummary, MessageCollector> {
        let config = SimulationConfig::from_model(model)?;
        let plan = ExecutionPlan::build(model)?;
        let num_threads = options.resolve_num_threads(&plan);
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
            lifecycle_order(&plan),
            &init_context,
            &mut nodes,
            ComponentCall::Initialize,
            &mut diagnostics,
        );

        let init_ok = init_ok
            && run_components(
                model,
                &plan,
                plan.c_components().iter().chain(plan.q_components()),
                &init_context,
                &mut nodes,
                ComponentCall::PostInitialize,
                &mut diagnostics,
            )
            .1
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
            let has_parallel_level = num_threads > 1
                && plan
                    .c_levels()
                    .iter()
                    .chain(plan.q_levels())
                    .any(|level| level.len() >= 2);
            let run_ok = if has_parallel_level {
                run_steps_parallel(
                    model,
                    &plan,
                    &config,
                    &mut nodes,
                    num_threads,
                    sink,
                    &mut steps_completed,
                    &mut final_time,
                    &mut diagnostics,
                )
            } else {
                run_steps_sequential(
                    model,
                    &plan,
                    &config,
                    &mut nodes,
                    sink,
                    &mut steps_completed,
                    &mut final_time,
                    &mut diagnostics,
                )
            };
            if !run_ok {
                had_error = true;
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
            lifecycle_order(&plan).take(initialized),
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
    /// Second-pass TLM initialization (`C -> Q`) after all components initialize.
    PostInitialize,
    /// Single fixed-step advancement.
    Step,
    /// Loop-breaker state update after initialization and after every component completes a step.
    UpdateState,
    /// Component cleanup after stepping or early abort.
    Finalize,
}

/// Returns all planned components in `Signal -> C -> Q -> PetriNet` lifecycle order.
fn lifecycle_order(plan: &ExecutionPlan) -> impl Iterator<Item = &ComponentPath> {
    plan.signal_components()
        .iter()
        .chain(plan.c_components())
        .chain(plan.q_components())
        .chain(plan.petri_net_components())
}

/// Runs all simulation timesteps sequentially on the calling thread.
#[allow(clippy::too_many_arguments)]
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn run_steps_sequential(
    model: &mut SimulationModel,
    plan: &ExecutionPlan,
    config: &SimulationConfig,
    nodes: &mut [NodeData],
    sink: &mut dyn SimulationOutputSink,
    steps_completed: &mut usize,
    final_time: &mut f64,
    diagnostics: &mut MessageCollector,
) -> bool {
    let num_steps = config.num_steps();
    for step in 1..=num_steps {
        let time = config.time_at_step(step);
        let step_context = SimulationContext::new(
            time,
            config.time_step(),
            config.start_time(),
            config.stop_time(),
        );

        let step_ok = run_components(
            model,
            plan,
            plan.signal_components()
                .iter()
                .chain(plan.c_levels().iter().flatten())
                .chain(plan.q_levels().iter().flatten())
                .chain(plan.petri_net_components()),
            &step_context,
            nodes,
            ComponentCall::Step,
            diagnostics,
        )
        .1 && run_components(
            model,
            plan,
            plan.loop_breaking_components(),
            &step_context,
            nodes,
            ComponentCall::UpdateState,
            diagnostics,
        )
        .1;
        if !step_ok {
            return false;
        }

        *steps_completed = step;
        *final_time = time;

        if let Err(sink_errors) = sink.on_step(step, time, nodes) {
            diagnostics.extend(sink_errors);
            return false;
        }
    }
    true
}

/// Per-component isolated workspace reused across timesteps during parallel TLM `C`/`Q` stepping.
struct ParallelComponentTask<'a> {
    /// Component path for deterministic diagnostic attribution.
    path: &'a ComponentPath,
    /// Exclusive mutable reference to the component instance.
    component: &'a mut SimulationComponent,
    /// Remapped port bindings referencing `local_nodes` (`0..local_nodes.len()`).
    local_bindings: ComponentPortBindings,
    /// Global node id corresponding to each slot of `local_nodes`, for zero-allocation refresh.
    local_global_ids: Vec<NodeId>,
    /// Whether this component exclusively owns writes to each slot of `local_nodes`.
    local_owned: Vec<bool>,
    /// Local node copies operated on exclusively by this task's worker thread.
    local_nodes: Vec<NodeData>,
    /// Pre-step snapshots for owned `SignalND` slots, indexed by `local_idx`, restored if an
    /// earlier component in the same parallel level fails before this task writes back.
    nd_backups: Vec<Vec<f64>>,
    /// Pairs of `(global_node_id, local_index)` owned by this component to write back after join.
    write_backs: Vec<(NodeId, usize)>,
    /// Whether this task ran during the current parallel level.
    executed: bool,
    /// Step result populated by the worker thread.
    result: Result<(), MessageCollector>,
}

/// Precomputed execution schedule for one dependency-free topological level of a TLM bucket.
enum BucketLevel<'a> {
    /// Single-component level executed directly on the main thread against `nodes`.
    Sequential(Vec<(&'a ComponentPath, &'a mut SimulationComponent)>),
    /// Multi-component independent level partitioned into reusable worker chunks.
    Parallel(Vec<Vec<ParallelComponentTask<'a>>>),
}

/// Precomputes reusable per-level workspaces for a TLM `C` or `Q` bucket once before stepping.
///
/// Deduplicates global [`NodeId`]s per component across all single ports and multiports so
/// multiple ports bound to the same node share one local [`NodeData`] slot (preserving aliasing).
fn build_bucket_schedule<'a>(
    plan: &'a ExecutionPlan,
    levels: &'a [Vec<ComponentPath>],
    causality: PortCausality,
    nodes: &[NodeData],
    num_threads: usize,
    comp_refs: &mut BTreeMap<&'a ComponentPath, &'a mut SimulationComponent>,
) -> Vec<BucketLevel<'a>> {
    let mut schedule = Vec::with_capacity(levels.len());

    for level in levels {
        if level.len() < 2 || num_threads <= 1 {
            let mut entries = Vec::with_capacity(level.len());
            for path in level {
                if let Some(component) = comp_refs.remove(path) {
                    entries.push((path, component));
                } else {
                    debug_assert!(false, "planned component {path:?} has no component");
                }
            }
            schedule.push(BucketLevel::Sequential(entries));
            continue;
        }

        let mut tasks = Vec::with_capacity(level.len());
        for path in level {
            let (Some(global_bindings), Some(component)) =
                (plan.port_bindings().get(path), comp_refs.remove(path))
            else {
                debug_assert!(
                    false,
                    "planned component {path:?} has no component or bindings"
                );
                continue;
            };

            let mut local_bindings = ComponentPortBindings::new();
            let mut global_to_local: BTreeMap<NodeId, usize> = BTreeMap::new();
            let mut local_global_ids = Vec::new();
            let mut local_nodes = Vec::new();
            let mut local_owned = Vec::new();

            // Bindings keep their global positions so pre-resolved handles stay valid. Duplicate
            // global node ids reuse the same local slot to preserve shared-node aliasing, and an
            // out-of-range global node id maps to `usize::MAX` so access still fails.
            let mut localize = |global_id: NodeId, owned: bool| {
                if nodes.get(global_id.index()).is_none() {
                    return NodeId::new(usize::MAX);
                }
                if let Some(&local_idx) = global_to_local.get(&global_id) {
                    if owned && let Some(flag) = local_owned.get_mut(local_idx) {
                        *flag = true;
                    }
                    NodeId::new(local_idx)
                } else {
                    let local_idx = local_nodes.len();
                    global_to_local.insert(global_id, local_idx);
                    local_global_ids.push(global_id);
                    local_nodes.push(NodeData::SignalScalar(0.0));
                    local_owned.push(owned);
                    NodeId::new(local_idx)
                }
            };

            for single in global_bindings.single_ports() {
                let owned = single.port_type().is_writable_in_tlm_phase(causality);
                local_bindings.push_single_port(SinglePortBinding::new(
                    single.key().clone(),
                    localize(single.node_id(), owned),
                    single.port_type(),
                    single.is_connected(),
                ));
            }

            for multi in global_bindings.multi_ports() {
                let owned = multi.port_type().is_writable_in_tlm_phase(causality);
                let local_ids = multi
                    .node_ids()
                    .iter()
                    .map(|&global_id| localize(global_id, owned))
                    .collect();
                local_bindings.push_multi_port(MultiPortBinding::new(
                    multi.key().clone(),
                    local_ids,
                    multi.port_type(),
                ));
            }

            let write_backs: Vec<(NodeId, usize)> = local_global_ids
                .iter()
                .zip(local_owned.iter())
                .enumerate()
                .filter_map(|(local_idx, (&global_id, &owned))| {
                    owned.then_some((global_id, local_idx))
                })
                .collect();

            let nd_backups = vec![Vec::new(); local_nodes.len()];
            tasks.push(ParallelComponentTask {
                path,
                component,
                local_bindings,
                local_global_ids,
                local_owned,
                local_nodes,
                nd_backups,
                write_backs,
                executed: false,
                result: Ok(()),
            });
        }

        let worker_count = num_threads.min(tasks.len()).max(1);
        let base_chunk = tasks.len().checked_div(worker_count).unwrap_or(1);
        let has_remainder = tasks.len().checked_rem(worker_count).unwrap_or(0) > 0;
        let chunk_size = base_chunk.saturating_add(usize::from(has_remainder)).max(1);

        let mut chunks = Vec::with_capacity(worker_count);
        let mut iter = tasks.into_iter();
        loop {
            let chunk: Vec<_> = iter.by_ref().take(chunk_size).collect();
            if chunk.is_empty() {
                break;
            }
            chunks.push(chunk);
        }

        schedule.push(BucketLevel::Parallel(chunks));
    }

    schedule
}

/// Runs a single chunk of parallel component tasks in-place.
fn execute_task_chunk(context: &SimulationContext, chunk: &mut [ParallelComponentTask<'_>]) {
    for task in chunk {
        task.executed = true;
        let mut ports = PortData::new(&task.local_bindings, &mut task.local_nodes);
        task.result = task.component.simulate_one_timestep(context, &mut ports);
        if task.result.is_err() {
            break;
        }
    }
}

/// Executes a precomputed TLM `C` or `Q` schedule level-by-level, reusing persistent worker
/// threads and per-component workspaces with deterministic write-back between levels.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn run_bucket_schedule<'a>(
    plan: &ExecutionPlan,
    schedule: &mut [BucketLevel<'a>],
    context: SimulationContext,
    nodes: &mut [NodeData],
    job_txs: &[std::sync::mpsc::SyncSender<(SimulationContext, Vec<ParallelComponentTask<'a>>)>],
    done_rxs: &[std::sync::mpsc::Receiver<Vec<ParallelComponentTask<'a>>>],
    diagnostics: &mut MessageCollector,
) -> bool {
    for level in schedule {
        match level {
            BucketLevel::Sequential(entries) => {
                for (path, component) in entries {
                    let Some(bindings) = plan.port_bindings().get(*path) else {
                        debug_assert!(false, "planned component {path:?} has no bindings");
                        continue;
                    };
                    let mut ports = PortData::new(bindings, nodes);
                    if let Err(errors) = component.simulate_one_timestep(&context, &mut ports) {
                        diagnostics.extend_with_object_path_prefix(&object_path(path), errors);
                        return false;
                    }
                }
            }
            BucketLevel::Parallel(chunks) => {
                // Refresh each workspace. Exclusively writable N-dimensional signals are moved
                // into their workspace so `Arc::make_mut` mutates in place without copying;
                // a pre-step snapshot is retained in `nd_backups` so an earlier component failure
                // in the same level can restore pre-step contents. Read-only nodes share their
                // backing buffer via `Arc::clone`.
                for chunk in chunks.iter_mut() {
                    for task in chunk.iter_mut() {
                        task.executed = false;
                        for (local_idx, ((&global_id, local_node), &owned)) in task
                            .local_global_ids
                            .iter()
                            .zip(task.local_nodes.iter_mut())
                            .zip(task.local_owned.iter())
                            .enumerate()
                        {
                            if let Some(src) = nodes.get_mut(global_id.index()) {
                                if owned && let NodeData::SignalND(values) = src {
                                    if let Some(backup) = task.nd_backups.get_mut(local_idx) {
                                        backup.clone_from(values);
                                    }
                                    std::mem::swap(local_node, src);
                                } else {
                                    local_node.clone_from(src);
                                }
                            }
                        }
                    }
                }

                // Dispatch chunks 1..N to persistent background workers while the main thread
                // executes chunk 0.
                let dispatched = chunks.len().saturating_sub(1);
                let mut sent_count: usize = 0;
                let mut worker_failed = false;
                for (worker_idx, chunk_slot) in chunks.iter_mut().skip(1).enumerate() {
                    let chunk = std::mem::take(chunk_slot);
                    if let Some(tx) = job_txs.get(worker_idx)
                        && tx.send((context, chunk)).is_ok()
                    {
                        sent_count = sent_count.saturating_add(1);
                    } else {
                        worker_failed = true;
                        break;
                    }
                }

                if !worker_failed && let Some(first_chunk) = chunks.first_mut() {
                    execute_task_chunk(&context, first_chunk);
                }

                for (worker_idx, chunk_slot) in
                    chunks.iter_mut().skip(1).take(sent_count).enumerate()
                {
                    if let Some(rx) = done_rxs.get(worker_idx)
                        && let Ok(returned) = rx.recv()
                    {
                        *chunk_slot = returned;
                    } else {
                        worker_failed = true;
                    }
                }

                if worker_failed || sent_count < dispatched {
                    restore_moved_nd_placeholders(chunks, nodes);
                    return false;
                }

                for chunk in chunks.iter_mut() {
                    for task in chunk.iter_mut() {
                        for &(global_id, local_idx) in &task.write_backs {
                            if let (Some(dst), Some(src)) = (
                                nodes.get_mut(global_id.index()),
                                task.local_nodes.get_mut(local_idx),
                            ) {
                                std::mem::swap(dst, src);
                            }
                        }
                        // Do not retain signal buffers between levels: the producer may
                        // update its buffer in place before this workspace is refreshed.
                        for node in &mut task.local_nodes {
                            if matches!(node, NodeData::SignalND(_)) {
                                *node = NodeData::SignalScalar(0.0);
                            }
                        }
                        if let Err(errors) = std::mem::replace(&mut task.result, Ok(())) {
                            diagnostics
                                .extend_with_object_path_prefix(&object_path(task.path), errors);
                            restore_moved_nd_placeholders(chunks, nodes);
                            return false;
                        }
                    }
                }
            }
        }
    }
    true
}

/// Restores `SignalND` nodes for any writable `SignalND` slots moved out of `nodes` before an
/// early abort: unexecuted tasks return their untouched pre-step buffers, while already-dispatched
/// tasks restore their pre-step snapshot so `Finalize` observes identical pre-step values and
/// width to sequential execution.
fn restore_moved_nd_placeholders(
    chunks: &mut [Vec<ParallelComponentTask<'_>>],
    nodes: &mut [NodeData],
) {
    for chunk in chunks.iter_mut() {
        for task in chunk.iter_mut() {
            for &(global_id, local_idx) in &task.write_backs {
                if let (Some(dst), Some(src)) = (
                    nodes.get_mut(global_id.index()),
                    task.local_nodes.get_mut(local_idx),
                ) && matches!(src, NodeData::SignalND(_))
                    && !matches!(dst, NodeData::SignalND(_))
                {
                    if task.executed {
                        let restored = task
                            .nd_backups
                            .get_mut(local_idx)
                            .map(std::mem::take)
                            .unwrap_or_default();
                        *dst = NodeData::SignalND(std::sync::Arc::new(restored));
                    } else {
                        std::mem::swap(dst, src);
                    }
                }
            }
        }
    }
}

/// Runs `call` on sequential components held in `comp_refs`, stopping at the first error.
fn run_component_refs<'a>(
    comp_refs: &mut BTreeMap<&'a ComponentPath, &'a mut SimulationComponent>,
    plan: &ExecutionPlan,
    paths: &[ComponentPath],
    context: &SimulationContext,
    nodes: &mut [NodeData],
    call: ComponentCall,
    diagnostics: &mut MessageCollector,
) -> bool {
    for path in paths {
        let (Some(bindings), Some(component)) =
            (plan.port_bindings().get(path), comp_refs.get_mut(path))
        else {
            debug_assert!(
                false,
                "planned component {path:?} has no component or bindings"
            );
            continue;
        };

        let mut ports = PortData::new(bindings, nodes);
        let result = match call {
            ComponentCall::Step => component.simulate_one_timestep(context, &mut ports),
            ComponentCall::UpdateState => component.update_state(context, &mut ports),
            ComponentCall::Initialize | ComponentCall::PostInitialize | ComponentCall::Finalize => {
                Ok(())
            }
        };
        if let Err(errors) = result {
            diagnostics.extend_with_object_path_prefix(&object_path(path), errors);
            return false;
        }
    }
    true
}

/// Runs all simulation timesteps using a single persistent scoped worker pool and precomputed
/// per-level TLM workspaces, avoiding per-step thread creation and binding/map allocations.
#[allow(clippy::too_many_arguments)]
fn run_steps_parallel(
    model: &mut SimulationModel,
    plan: &ExecutionPlan,
    config: &SimulationConfig,
    nodes: &mut [NodeData],
    num_threads: usize,
    sink: &mut dyn SimulationOutputSink,
    steps_completed: &mut usize,
    final_time: &mut f64,
    diagnostics: &mut MessageCollector,
) -> bool {
    let mut comp_refs: BTreeMap<&ComponentPath, &mut SimulationComponent> =
        model.components_mut().iter_mut().collect();
    let mut c_schedule = build_bucket_schedule(
        plan,
        plan.c_levels(),
        PortCausality::C,
        nodes,
        num_threads,
        &mut comp_refs,
    );
    let mut q_schedule = build_bucket_schedule(
        plan,
        plan.q_levels(),
        PortCausality::Q,
        nodes,
        num_threads,
        &mut comp_refs,
    );

    let max_chunks = c_schedule
        .iter()
        .chain(q_schedule.iter())
        .filter_map(|level| match level {
            BucketLevel::Parallel(chunks) => Some(chunks.len()),
            BucketLevel::Sequential(_) => None,
        })
        .max()
        .unwrap_or(1);
    let background_workers = max_chunks.saturating_sub(1);

    std::thread::scope(|scope| {
        let mut job_txs = Vec::with_capacity(background_workers);
        let mut done_rxs = Vec::with_capacity(background_workers);

        for _ in 0..background_workers {
            let (job_tx, job_rx) = std::sync::mpsc::sync_channel::<(
                SimulationContext,
                Vec<ParallelComponentTask<'_>>,
            )>(0);
            let (done_tx, done_rx) =
                std::sync::mpsc::sync_channel::<Vec<ParallelComponentTask<'_>>>(0);
            if let Err(error) = std::thread::Builder::new().spawn_scoped(scope, move || {
                while let Ok((context, mut chunk)) = job_rx.recv() {
                    execute_task_chunk(&context, &mut chunk);
                    if done_tx.send(chunk).is_err() {
                        break;
                    }
                }
            }) {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Project,
                        "simulation_worker_spawn_failed",
                    )
                    .with_extra_detail(Some(error.to_string().into()))
                    .build(),
                );
                return false;
            }
            job_txs.push(job_tx);
            done_rxs.push(done_rx);
        }

        let num_steps = config.num_steps();
        for step in 1..=num_steps {
            let time = config.time_at_step(step);
            let step_context = SimulationContext::new(
                time,
                config.time_step(),
                config.start_time(),
                config.stop_time(),
            );

            let step_ok = run_component_refs(
                &mut comp_refs,
                plan,
                plan.signal_components(),
                &step_context,
                nodes,
                ComponentCall::Step,
                diagnostics,
            ) && run_bucket_schedule(
                plan,
                &mut c_schedule,
                step_context,
                nodes,
                &job_txs,
                &done_rxs,
                diagnostics,
            ) && run_bucket_schedule(
                plan,
                &mut q_schedule,
                step_context,
                nodes,
                &job_txs,
                &done_rxs,
                diagnostics,
            ) && run_component_refs(
                &mut comp_refs,
                plan,
                plan.petri_net_components(),
                &step_context,
                nodes,
                ComponentCall::Step,
                diagnostics,
            ) && run_component_refs(
                &mut comp_refs,
                plan,
                plan.loop_breaking_components(),
                &step_context,
                nodes,
                ComponentCall::UpdateState,
                diagnostics,
            );
            if !step_ok {
                return false;
            }

            *steps_completed = step;
            *final_time = time;

            if let Err(sink_errors) = sink.on_step(step, time, nodes) {
                diagnostics.extend(sink_errors);
                return false;
            }
        }

        true
    })
}

/// Executes `call` on each component in `paths` order.
///
/// Every call except [`ComponentCall::Finalize`] stops at the first failure, so later components
/// never consume invalid data. Finalization runs on every component and collects all errors.
///
/// Returns the number of leading components that completed successfully and whether every
/// executed call succeeded.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn run_components<'a>(
    model: &mut SimulationModel,
    plan: &ExecutionPlan,
    paths: impl IntoIterator<Item = &'a ComponentPath>,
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
            ComponentCall::PostInitialize => component.post_initialize(context, &mut ports),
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
    use crate::test_support::evaluated_globals;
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

        let summary =
            SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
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
        assert!(
            SimulationEngine::run(
                &mut init_model,
                &SimulationOptions::default(),
                &mut init_sink
            )
            .is_err()
        );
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
        assert!(
            SimulationEngine::run(
                &mut step_model,
                &SimulationOptions::default(),
                &mut step_sink
            )
            .is_err()
        );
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
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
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

    #[test]
    fn parallel_c_q_execution_matches_sequential_results_exactly() {
        #[derive(Default)]
        struct SnapshotSink {
            flows: Vec<Vec<f64>>,
        }

        impl SimulationOutputSink for SnapshotSink {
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
                nodes: &[NodeData],
            ) -> Result<(), MessageCollector> {
                let step_flows = nodes
                    .iter()
                    .filter_map(|node| {
                        if let NodeData::Hydraulic(h) = node {
                            Some(h.flow)
                        } else {
                            None
                        }
                    })
                    .collect();
                self.flows.push(step_flows);
                Ok(())
            }

            fn on_finalize(&mut self, _steps_completed: usize) -> Result<(), MessageCollector> {
                Ok(())
            }
        }

        let build_multi_tlm = || {
            let mut components = std::collections::BTreeMap::new();
            let mut nodes = Vec::new();
            for i in 0..4 {
                let vol = path(&format!("vol{i}"));
                let orifice = path(&format!("orifice{i}"));
                let pressure = 100_000.0 + f64::from(i) * 50_000.0;
                components.insert(
                    vol.clone(),
                    SimulationComponent::from_c(PressureWaveSource {
                        pressure,
                        zc: 1_000.0,
                        p1: None,
                    }),
                );
                components.insert(
                    orifice.clone(),
                    SimulationComponent::from_q(LinearOrifice {
                        resistance: 9_000.0,
                        p1: None,
                        finalized: Arc::new(Mutex::new(false)),
                    }),
                );
                nodes.push(SimulationNode::new(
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
                ));
            }
            let port_bindings = ComponentPortBindings::from_nodes(&nodes);
            SimulationModel::new(
                "Parallel TLM".into(),
                evaluated_globals("0.0", "0.01", "0.001"),
                components,
                nodes,
                port_bindings,
            )
        };

        let mut seq_model = build_multi_tlm();
        let mut par_model = build_multi_tlm();
        let mut seq_sink = SnapshotSink::default();
        let mut par_sink = SnapshotSink::default();

        SimulationEngine::run(
            &mut seq_model,
            &SimulationOptions::new().with_num_threads(1),
            &mut seq_sink,
        )
        .unwrap();
        SimulationEngine::run(
            &mut par_model,
            &SimulationOptions::new().with_num_threads(4),
            &mut par_sink,
        )
        .unwrap();

        assert_eq!(seq_sink.flows.len(), 10);
        assert_eq!(seq_sink.flows, par_sink.flows);
        assert_eq!(seq_sink.flows[0], vec![10.0, 15.0, 20.0, 25.0]);
    }

    #[test]
    fn parallel_tlm_respects_same_bucket_signal_dependencies() {
        #[derive(Debug)]
        struct UpstreamQ {
            scale: f64,
            out: Option<PortHandle>,
        }

        impl QComponent for UpstreamQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                self.out = Some(ports.port("out")?);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                ports.set_signal_scalar(self.out.unwrap(), context.time() * self.scale)?;
                Ok(())
            }
        }

        #[derive(Debug)]
        struct DownstreamQ {
            inp: Option<PortHandle>,
            out: Option<PortHandle>,
        }

        impl QComponent for DownstreamQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                self.inp = Some(ports.port("in")?);
                self.out = Some(ports.port("out")?);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let value = ports.signal_scalar(self.inp.unwrap())?;
                ports.set_signal_scalar(self.out.unwrap(), value + 10.0)?;
                Ok(())
            }
        }

        let build = || {
            let mut components = std::collections::BTreeMap::new();
            let mut nodes = Vec::new();
            for i in 0..2 {
                let up = path(&format!("up_{i}"));
                let down = path(&format!("down_{i}"));
                components.insert(
                    up.clone(),
                    SimulationComponent::from_q(UpstreamQ {
                        scale: f64::from(i + 1) * 100.0,
                        out: None,
                    }),
                );
                components.insert(
                    down.clone(),
                    SimulationComponent::from_q(DownstreamQ {
                        inp: None,
                        out: None,
                    }),
                );
                nodes.push(SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![
                        SimulationEndpoint::new(
                            up,
                            port("out"),
                            None,
                            PortType::Output(SignalKind::Scalar),
                        ),
                        SimulationEndpoint::new(
                            down.clone(),
                            port("in"),
                            None,
                            PortType::Input(SignalKind::Scalar),
                        ),
                    ],
                ));
                nodes.push(SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![SimulationEndpoint::new(
                        down,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    )],
                ));
            }
            let bindings = ComponentPortBindings::from_nodes(&nodes);
            SimulationModel::new(
                "Same-Bucket Signal Deps".into(),
                evaluated_globals("0.0", "0.005", "0.001"),
                components,
                nodes,
                bindings,
            )
        };

        let mut seq_model = build();
        let mut par_model = build();
        let mut seq_sink = ScalarRecorder::default();
        let mut par_sink = ScalarRecorder::default();

        SimulationEngine::run(
            &mut seq_model,
            &SimulationOptions::new().with_num_threads(1),
            &mut seq_sink,
        )
        .unwrap();
        SimulationEngine::run(
            &mut par_model,
            &SimulationOptions::new().with_num_threads(4),
            &mut par_sink,
        )
        .unwrap();

        assert_eq!(seq_sink.samples, par_sink.samples);
        // Step 1 (t = 0.001): up_0 = 0.1 -> down_0 = 10.1; up_1 = 0.2 -> down_1 = 10.2.
        assert!((par_sink.samples[1][1] - 10.1).abs() < 1e-12);
        assert!((par_sink.samples[1][3] - 10.2).abs() < 1e-12);
    }

    #[test]
    fn parallel_tlm_fanout_shares_and_releases_nd_signal_buffers() {
        #[derive(Debug, Default)]
        struct Writer(Option<PortHandle>);

        impl QComponent for Writer {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                self.0 = Some(ports.port("output")?);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let output = ports.signal_nd_mut(self.0.unwrap())?;
                output.resize(4096, 0.0);
                output.fill(context.time());
                Ok(())
            }
        }

        #[derive(Debug)]
        struct Reader {
            input: Option<PortHandle>,
            samples: Arc<Mutex<Vec<(usize, f64)>>>,
        }

        impl QComponent for Reader {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                self.input = Some(ports.port("input")?);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let values = ports.signal_nd(self.input.unwrap())?;
                if let Some(&value) = values.first() {
                    self.samples
                        .lock()
                        .unwrap()
                        .push((values.as_ptr().addr(), value));
                }
                Ok(())
            }
        }

        let writer = path("writer");
        let samples = Arc::new(Mutex::new(Vec::new()));
        let mut components = std::collections::BTreeMap::new();
        components.insert(
            writer.clone(),
            SimulationComponent::from_q(Writer::default()),
        );
        let kind = SignalKind::NDimensional;
        let mut endpoints = vec![SimulationEndpoint::new(
            writer,
            port("output"),
            None,
            PortType::Output(kind),
        )];
        for name in ["reader_a", "reader_b"] {
            let reader = path(name);
            components.insert(
                reader.clone(),
                SimulationComponent::from_q(Reader {
                    input: None,
                    samples: Arc::clone(&samples),
                }),
            );
            endpoints.push(SimulationEndpoint::new(
                reader,
                port("input"),
                None,
                PortType::Input(kind),
            ));
        }
        let nodes = vec![SimulationNode::new(NodeKind::Signal(kind), endpoints)];
        let bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "ND signal fan-out".into(),
            evaluated_globals("0.0", "0.002", "0.001"),
            components,
            nodes,
            bindings,
        );
        SimulationEngine::run(
            &mut model,
            &SimulationOptions::new().with_num_threads(2),
            &mut NoopOutputSink,
        )
        .unwrap();

        let samples = samples.lock().unwrap();
        let address = samples[0].0;
        assert_eq!(
            *samples,
            [
                (address, 0.001),
                (address, 0.001),
                (address, 0.002),
                (address, 0.002),
            ]
        );
    }

    #[test]
    fn parallel_tlm_moves_writable_nd_signal_buffers_without_copying() {
        #[derive(Debug)]
        struct InPlaceProducer {
            output: Option<PortHandle>,
            addresses: Arc<Mutex<Vec<usize>>>,
        }

        impl QComponent for InPlaceProducer {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let output = ports.port("output")?;
                let values = ports.signal_nd_mut(output)?;
                values.extend_from_slice(&[0.0; 16]);
                self.addresses.lock().unwrap().push(values.as_ptr().addr());
                self.output = Some(output);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let values = ports.signal_nd_mut(self.output.unwrap())?;
                values[0] = context.time();
                self.addresses.lock().unwrap().push(values.as_ptr().addr());
                Ok(())
            }
        }

        let kind = SignalKind::NDimensional;
        let mut components = std::collections::BTreeMap::new();
        let mut nodes = Vec::new();
        let mut recorded = Vec::new();
        for name in ["producer_a", "producer_b"] {
            let producer = path(name);
            let addresses = Arc::new(Mutex::new(Vec::new()));
            components.insert(
                producer.clone(),
                SimulationComponent::from_q(InPlaceProducer {
                    output: None,
                    addresses: Arc::clone(&addresses),
                }),
            );
            nodes.push(SimulationNode::new(
                NodeKind::Signal(kind),
                vec![SimulationEndpoint::new(
                    producer,
                    port("output"),
                    None,
                    PortType::Output(kind),
                )],
            ));
            recorded.push(addresses);
        }

        let bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Parallel ND producers".into(),
            evaluated_globals("0.0", "0.003", "0.001"),
            components,
            nodes,
            bindings,
        );
        SimulationEngine::run(
            &mut model,
            &SimulationOptions::new().with_num_threads(2),
            &mut NoopOutputSink,
        )
        .unwrap();

        for addresses in recorded {
            let addrs = addresses.lock().unwrap();
            assert_eq!(addrs.len(), 4);
            assert!(
                addrs.iter().all(|&addr| addr == addrs[0]),
                "writable ND buffer was reallocated/copied across parallel steps: {addrs:?}"
            );
        }
    }

    #[test]
    fn parallel_tlm_respects_same_bucket_power_dependencies() {
        #[derive(Debug)]
        struct PowerWriterQ {
            scale: f64,
            power: Option<PortHandle>,
        }

        impl QComponent for PowerWriterQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let power = ports.port("p")?;
                ports.hydraulic_mut(power)?.flow = 42.0;
                self.power = Some(power);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                ports.hydraulic_mut(self.power.unwrap())?.flow = context.time() * self.scale;
                Ok(())
            }
        }

        #[derive(Debug)]
        struct PowerObserverQ {
            observer: Option<PortHandle>,
            out: Option<PortHandle>,
            write_to_observer: bool,
        }

        impl QComponent for PowerObserverQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let observer = ports.port("obs")?;
                let out = ports.port("out")?;
                ports.set_signal_scalar(out, ports.hydraulic(observer)?.flow)?;
                self.observer = Some(observer);
                self.out = Some(out);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let observer = self.observer.unwrap();
                if self.write_to_observer {
                    ports.hydraulic_mut(observer)?.flow = 0.0;
                }
                let flow = ports.hydraulic(observer)?.flow;
                ports.set_signal_scalar(self.out.unwrap(), flow + 10.0)?;
                Ok(())
            }
        }

        #[derive(Debug, Default)]
        struct ScalarOutputRecorder(Vec<Vec<f64>>);

        impl SimulationOutputSink for ScalarOutputRecorder {
            fn on_initialize(
                &mut self,
                _model: &SimulationModel,
                _plan: &ExecutionPlan,
                _config: &SimulationConfig,
                nodes: &[NodeData],
            ) -> Result<(), MessageCollector> {
                self.on_step(0, 0.0, nodes)
            }

            fn on_step(
                &mut self,
                _step: usize,
                _time: f64,
                nodes: &[NodeData],
            ) -> Result<(), MessageCollector> {
                self.0.push(
                    nodes
                        .iter()
                        .filter_map(|node| {
                            if let NodeData::SignalScalar(v) = *node {
                                Some(v)
                            } else {
                                None
                            }
                        })
                        .collect(),
                );
                Ok(())
            }

            fn on_finalize(&mut self, _steps_completed: usize) -> Result<(), MessageCollector> {
                Ok(())
            }
        }

        let build = |read_port: PortType, write_to_observer: bool, binding_only: bool| {
            let mut components = std::collections::BTreeMap::new();
            let mut nodes = Vec::new();
            for i in 0..2 {
                let writer = path(&format!("writer_{i}"));
                let observer = path(&format!("observer_{i}"));
                components.insert(
                    writer.clone(),
                    SimulationComponent::from_q(PowerWriterQ {
                        scale: f64::from(i + 1) * 100.0,
                        power: None,
                    }),
                );
                components.insert(
                    observer.clone(),
                    SimulationComponent::from_q(PowerObserverQ {
                        observer: None,
                        out: None,
                        write_to_observer,
                    }),
                );
                let mut endpoints = vec![SimulationEndpoint::new(
                    writer,
                    port("p"),
                    None,
                    PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                )];
                if !binding_only {
                    endpoints.push(SimulationEndpoint::new(
                        observer.clone(),
                        port("obs"),
                        None,
                        read_port,
                    ));
                }
                nodes.push(SimulationNode::new(
                    NodeKind::Power(PowerKind::Hydraulic),
                    endpoints,
                ));
                nodes.push(SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![SimulationEndpoint::new(
                        observer,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    )],
                ));
            }
            let mut bindings = ComponentPortBindings::from_nodes(&nodes);
            if binding_only {
                for i in 0..2 {
                    bindings
                        .get_mut(&path(&format!("observer_{i}")))
                        .unwrap()
                        .push_single_port(SinglePortBinding::new(
                            port("obs"),
                            NodeId::new(i * 2),
                            read_port,
                            true,
                        ));
                }
            }
            SimulationModel::new(
                "Same-Bucket Power Dependencies".into(),
                evaluated_globals("0.0", "0.005", "0.001"),
                components,
                nodes,
                bindings,
            )
        };

        for (read_port, binding_only) in [
            (PortType::PowerRead(PowerKind::Hydraulic), false),
            (PortType::PowerRead(PowerKind::Hydraulic), true),
            (
                PortType::Power(PowerKind::Hydraulic, PortCausality::C),
                false,
            ),
        ] {
            let mut seq_sink = ScalarOutputRecorder::default();
            let mut par_sink = ScalarOutputRecorder::default();

            SimulationEngine::run(
                &mut build(read_port, false, binding_only),
                &SimulationOptions::new().with_num_threads(1),
                &mut seq_sink,
            )
            .unwrap();
            SimulationEngine::run(
                &mut build(read_port, false, binding_only),
                &SimulationOptions::new().with_num_threads(4),
                &mut par_sink,
            )
            .unwrap();

            assert_eq!(seq_sink.0, par_sink.0, "{read_port:?}");
            // Initialization is still in path order, before the writers seed the flow.
            assert_eq!(par_sink.0[0], [0.0, 0.0]);
            // Step 1 (t = 0.001): the two writers produce flows of 0.1 and 0.2.
            assert!((par_sink.0[1][0] - 10.1).abs() < 1e-12);
            assert!((par_sink.0[1][1] - 10.2).abs() < 1e-12);

            for threads in [1, 2] {
                let errors = SimulationEngine::run(
                    &mut build(read_port, true, binding_only),
                    &SimulationOptions::new().with_num_threads(threads),
                    &mut NoopOutputSink,
                )
                .unwrap_err();
                assert!(errors.iter().any(|message| {
                    message.translate_data().message_key().as_str() == "simulation_port_read_only"
                }));
            }
        }
    }

    #[test]
    fn parallel_tlm_preserves_shared_node_aliasing_across_ports() {
        #[derive(Debug)]
        struct SelfObservingQ {
            flow_value: f64,
            power: Option<PortHandle>,
            observer: Option<PortHandle>,
            observed_out: Option<PortHandle>,
        }

        impl QComponent for SelfObservingQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                self.power = Some(ports.port("p")?);
                self.observer = Some(ports.port("obs")?);
                self.observed_out = Some(ports.port("out")?);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let flow = self.flow_value + context.time();
                ports.hydraulic_mut(self.power.unwrap())?.flow = flow;
                let observed = ports.hydraulic(self.observer.unwrap())?.flow;
                ports.set_signal_scalar(self.observed_out.unwrap(), observed)?;
                Ok(())
            }
        }

        #[derive(Debug, Default)]
        struct OutputRecorder(Vec<Vec<f64>>);

        impl SimulationOutputSink for OutputRecorder {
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
                nodes: &[NodeData],
            ) -> Result<(), MessageCollector> {
                self.0.push(
                    nodes
                        .iter()
                        .filter_map(|node| {
                            if let NodeData::SignalScalar(v) = *node {
                                Some(v)
                            } else {
                                None
                            }
                        })
                        .collect(),
                );
                Ok(())
            }

            fn on_finalize(&mut self, _steps_completed: usize) -> Result<(), MessageCollector> {
                Ok(())
            }
        }

        let build = || {
            let mut components = std::collections::BTreeMap::new();
            let mut nodes = Vec::new();
            for i in 0..2 {
                let q = path(&format!("comp_{i}"));
                components.insert(
                    q.clone(),
                    SimulationComponent::from_q(SelfObservingQ {
                        flow_value: f64::from(i + 1) * 5.0,
                        power: None,
                        observer: None,
                        observed_out: None,
                    }),
                );
                nodes.push(SimulationNode::new(
                    NodeKind::Power(PowerKind::Hydraulic),
                    vec![
                        SimulationEndpoint::new(
                            q.clone(),
                            port("p"),
                            None,
                            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                        ),
                        SimulationEndpoint::new(
                            q.clone(),
                            port("obs"),
                            None,
                            PortType::PowerRead(PowerKind::Hydraulic),
                        ),
                    ],
                ));
                nodes.push(SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![SimulationEndpoint::new(
                        q,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    )],
                ));
            }
            let bindings = ComponentPortBindings::from_nodes(&nodes);
            SimulationModel::new(
                "Aliased Ports".into(),
                evaluated_globals("0.0", "0.003", "0.001"),
                components,
                nodes,
                bindings,
            )
        };

        let mut seq_model = build();
        let mut par_model = build();
        let mut seq_sink = OutputRecorder::default();
        let mut par_sink = OutputRecorder::default();

        SimulationEngine::run(
            &mut seq_model,
            &SimulationOptions::new().with_num_threads(1),
            &mut seq_sink,
        )
        .unwrap();
        SimulationEngine::run(
            &mut par_model,
            &SimulationOptions::new().with_num_threads(4),
            &mut par_sink,
        )
        .unwrap();

        assert_eq!(seq_sink.0, par_sink.0);
        assert!((par_sink.0[0][0] - 5.001).abs() < 1e-12);
        assert!((par_sink.0[0][1] - 10.001).abs() < 1e-12);
    }

    #[test]
    fn parallel_tlm_discards_node_writes_after_first_planned_failure() {
        #[derive(Debug)]
        struct WriteOrFailQ {
            fail: bool,
            finalized_outputs: Arc<Mutex<Vec<f64>>>,
        }

        impl QComponent for WriteOrFailQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                _ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let out = ports.port("out")?;
                ports.set_signal_scalar(out, 1.0)?;
                if self.fail {
                    return Err(MessageCollector::from(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Component,
                            "test_step_failure",
                        )
                        .build(),
                    ));
                }
                Ok(())
            }

            fn finalize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let out = ports.port("out")?;
                self.finalized_outputs
                    .lock()
                    .unwrap()
                    .push(ports.signal_scalar(out)?);
                Ok(())
            }
        }

        for threads in [1, 2, 3] {
            let finalized_outputs = Arc::new(Mutex::new(Vec::new()));
            let mut components = BTreeMap::new();
            let mut nodes = Vec::new();
            for (name, fail) in [("comp_0", false), ("comp_1", true), ("comp_2", false)] {
                let component = path(name);
                components.insert(
                    component.clone(),
                    SimulationComponent::from_q(WriteOrFailQ {
                        fail,
                        finalized_outputs: Arc::clone(&finalized_outputs),
                    }),
                );
                nodes.push(SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![SimulationEndpoint::new(
                        component,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    )],
                ));
            }
            let bindings = ComponentPortBindings::from_nodes(&nodes);
            let mut model = SimulationModel::new(
                "Failed TLM step".into(),
                evaluated_globals("0.0", "0.005", "0.001"),
                components,
                nodes,
                bindings,
            );
            let mut sink = LifecycleSink::default();
            let errors = SimulationEngine::run(
                &mut model,
                &SimulationOptions::new().with_num_threads(threads),
                &mut sink,
            )
            .unwrap_err();
            assert!(errors.has_errors());
            assert_eq!(*finalized_outputs.lock().unwrap(), [1.0, 1.0, 0.0]);
            assert_eq!(sink.steps_recorded, 0);
            assert_eq!(sink.finalized_steps, Some(0));
        }
    }

    #[test]
    fn parallel_tlm_restores_nd_signal_buffers_after_earlier_failure() {
        #[derive(Debug)]
        struct NdWriteOrFailQ {
            init_values: [f64; 2],
            step_values: [f64; 2],
            fail: bool,
            finalized_outputs: Arc<Mutex<Vec<Vec<f64>>>>,
        }

        impl QComponent for NdWriteOrFailQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let out = ports.port("out")?;
                ports
                    .signal_nd_mut(out)?
                    .extend_from_slice(&self.init_values);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let out = ports.port("out")?;
                let values = ports.signal_nd_mut(out)?;
                values.clear();
                values.extend_from_slice(&self.step_values);
                if self.fail {
                    return Err(MessageCollector::from(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Component,
                            "test_nd_step_failure",
                        )
                        .build(),
                    ));
                }
                Ok(())
            }

            fn finalize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let out = ports.port("out")?;
                self.finalized_outputs
                    .lock()
                    .unwrap()
                    .push(ports.signal_nd(out)?.to_vec());
                Ok(())
            }
        }

        let kind = SignalKind::NDimensional;
        for threads in [1, 2, 3] {
            let finalized_outputs = Arc::new(Mutex::new(Vec::new()));
            let mut components = BTreeMap::new();
            let mut nodes = Vec::new();
            for (name, init_values, step_values, fail) in [
                ("comp_0", [10.0, 20.0], [11.0, 21.0], false),
                ("comp_1", [20.0, 30.0], [21.0, 31.0], true),
                ("comp_2", [30.0, 40.0], [31.0, 41.0], false),
            ] {
                let component = path(name);
                components.insert(
                    component.clone(),
                    SimulationComponent::from_q(NdWriteOrFailQ {
                        init_values,
                        step_values,
                        fail,
                        finalized_outputs: Arc::clone(&finalized_outputs),
                    }),
                );
                nodes.push(SimulationNode::new(
                    NodeKind::Signal(kind),
                    vec![SimulationEndpoint::new(
                        component,
                        port("out"),
                        None,
                        PortType::Output(kind),
                    )],
                ));
            }
            let bindings = ComponentPortBindings::from_nodes(&nodes);
            let mut model = SimulationModel::new(
                "Failed ND TLM step".into(),
                evaluated_globals("0.0", "0.005", "0.001"),
                components,
                nodes,
                bindings,
            );
            let mut sink = LifecycleSink::default();
            let errors = SimulationEngine::run(
                &mut model,
                &SimulationOptions::new().with_num_threads(threads),
                &mut sink,
            )
            .unwrap_err();
            assert!(errors.has_errors());
            assert_eq!(
                *finalized_outputs.lock().unwrap(),
                vec![vec![11.0, 21.0], vec![21.0, 31.0], vec![30.0, 40.0]],
                "threads={threads}"
            );
            assert_eq!(sink.steps_recorded, 0);
            assert_eq!(sink.finalized_steps, Some(0));
        }
    }

    #[test]
    fn parallel_tlm_worker_panic_aborts_immediately_without_recording_step() {
        #[derive(Debug)]
        struct PanicOnStepQ {
            panic_on_step: Option<usize>,
            step: usize,
        }

        impl QComponent for PanicOnStepQ {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                _ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                Ok(())
            }

            #[allow(clippy::panic_in_result_fn)]
            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                _ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                self.step += 1;
                assert!(
                    self.panic_on_step != Some(self.step),
                    "simulated worker panic"
                );
                Ok(())
            }
        }

        #[derive(Debug, Default)]
        struct CountingSink {
            steps: Arc<Mutex<usize>>,
        }

        impl SimulationOutputSink for CountingSink {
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
                *self.steps.lock().unwrap() += 1;
                Ok(())
            }

            fn on_finalize(&mut self, _steps_completed: usize) -> Result<(), MessageCollector> {
                Ok(())
            }
        }

        let mut components = std::collections::BTreeMap::new();
        // `comp_0` runs in chunk 0 on the main thread; `comp_1` runs on the background worker.
        components.insert(
            path("comp_0"),
            SimulationComponent::from_q(PanicOnStepQ {
                panic_on_step: None,
                step: 0,
            }),
        );
        components.insert(
            path("comp_1"),
            SimulationComponent::from_q(PanicOnStepQ {
                panic_on_step: Some(2),
                step: 0,
            }),
        );

        let mut model = SimulationModel::new(
            "Worker Panic".into(),
            evaluated_globals("0.0", "0.01", "0.001"),
            components,
            Vec::new(),
            std::collections::BTreeMap::new(),
        );
        let recorded_steps = Arc::new(Mutex::new(0));
        let mut sink = CountingSink {
            steps: Arc::clone(&recorded_steps),
        };

        let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            drop(SimulationEngine::run(
                &mut model,
                &SimulationOptions::new().with_num_threads(2),
                &mut sink,
            ));
        }));

        assert!(panic_result.is_err(), "worker panic must propagate");
        assert_eq!(
            *recorded_steps.lock().unwrap(),
            1,
            "sink must not record the panicked step or any later steps"
        );
    }

    #[test]
    fn auto_thread_heuristic_stays_sequential_for_small_models_and_scales_for_large_ones() {
        assert_eq!(suggest_num_threads(0, 8), 1);
        assert_eq!(suggest_num_threads(3, 8), 1);
        assert_eq!(suggest_num_threads(15, 8), 1);
        assert_eq!(suggest_num_threads(16, 8), 4);
        assert_eq!(suggest_num_threads(24, 8), 6);
        assert_eq!(suggest_num_threads(100, 8), 8);
        assert_eq!(suggest_num_threads(100, 1), 1);

        let options = SimulationOptions::new();
        assert_eq!(options.num_threads(), 0);
        assert_eq!(options.with_num_threads(3).num_threads(), 3);
    }
}
