//! Execution context and port-data placeholders passed to simulation component lifecycle methods.

/// Timing and execution metadata for a simulation step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimulationContext {
    /// Current simulation time in seconds.
    time: f64,
    /// Fixed simulation time step in seconds.
    time_step: f64,
    /// Configured simulation start time in seconds.
    start_time: f64,
    /// Configured simulation stop time in seconds.
    stop_time: f64,
}

impl SimulationContext {
    /// Creates a new simulation context for the given timing values.
    #[must_use]
    pub const fn new(time: f64, time_step: f64, start_time: f64, stop_time: f64) -> Self {
        Self {
            time,
            time_step,
            start_time,
            stop_time,
        }
    }

    /// Returns the current simulation time in seconds.
    #[must_use]
    pub const fn time(&self) -> f64 {
        self.time
    }

    /// Returns the simulation time step in seconds.
    #[must_use]
    pub const fn time_step(&self) -> f64 {
        self.time_step
    }

    /// Returns the configured simulation start time in seconds.
    #[must_use]
    pub const fn start_time(&self) -> f64 {
        self.start_time
    }

    /// Returns the configured simulation stop time in seconds.
    #[must_use]
    pub const fn stop_time(&self) -> f64 {
        self.stop_time
    }
}

/// Placeholder container for connected port and TLM node values during simulation.
///
/// This type will be expanded with concrete TLM node, signal, and Petri-net port
/// accessors once the simulation engine's node storage is defined.
#[derive(Debug, Default)]
pub struct PortData {
    /// Prevents direct struct-literal construction outside this crate so fields can be added
    /// without breaking callers.
    _private: (),
}

impl PortData {
    /// Creates an empty [`PortData`] placeholder.
    #[must_use]
    pub const fn new() -> Self {
        Self { _private: () }
    }
}
