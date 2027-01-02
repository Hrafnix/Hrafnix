//! Simulation component traits.

use crate::context::{PortData, SimulationContext};
use hrafnix_message::message_collector::MessageCollector;
use std::fmt::Debug;

/// A TLM Q-type component (resistive, inertial, or flow-computing).
///
/// Q-type components read wave variables from connected C-type nodes and compute
/// flow and effort variables each time step.
///
/// Built-in component parameters are validated finite before construction, and computed
/// outputs are validated finite via [`crate::ensure_finite`] (or
/// [`PortData::set_finite_signal_scalar`] for scalar signal ports).
pub trait QComponent: Debug + Send {
    /// Initializes component state before the first simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if initialization fails.
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Optional second-pass initialization run after all components have completed
    /// [`Self::initialize`] and all C-type components have completed [`CComponent::post_initialize`].
    ///
    /// Q-type components can use this hook to compute initial effort variables (such as forces
    /// or pressures) from seeded wave variables before the `t = start_time` output sample is
    /// recorded.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if post-initialization fails.
    fn post_initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let _ = (context, ports);
        Ok(())
    }

    /// Advances the component by one simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the time step fails.
    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Performs optional cleanup after the final simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if finalization fails.
    fn finalize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let _ = (context, ports);
        Ok(())
    }
}

/// A TLM C-type component (capacitive or wave-emitting).
///
/// C-type components read flow and effort variables from connected Q-type components
/// and compute wave variables and characteristic impedances each time step.
///
/// Built-in component parameters are validated finite before construction, and computed
/// outputs are validated finite via [`crate::ensure_finite`] (or
/// [`PortData::set_finite_signal_scalar`] for scalar signal ports).
pub trait CComponent: Debug + Send {
    /// Initializes component state before the first simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if initialization fails.
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Optional second-pass initialization run after all components have completed
    /// [`Self::initialize`] and before Q-type [`QComponent::post_initialize`] and the `t = start_time`
    /// output sample.
    ///
    /// C-type components can use this hook to seed initial wave variables from Q-component start
    /// positions and velocities.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if post-initialization fails.
    fn post_initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let _ = (context, ports);
        Ok(())
    }

    /// Advances the component by one simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the time step fails.
    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Performs optional cleanup after the final simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if finalization fails.
    fn finalize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let _ = (context, ports);
        Ok(())
    }
}

/// A directional signal component.
///
/// Signal components read directional input signals and compute output signals
/// (such as math operations, filters, controllers, sources, and sensors).
///
/// Built-in component parameters are validated finite and domain-constrained by the expression
/// engine, definition constraints, and `extract_number` before construction; outputs are
/// validated finite through [`PortData::set_finite_signal_scalar`] / [`crate::ensure_finite`].
pub trait SignalComponent: Debug + Send {
    /// Initializes component state before the first simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if initialization fails.
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Advances the component by one simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the time step fails.
    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Returns whether this signal component breaks algebraic loops (for example, a unit delay
    /// whose output depends only on previous-step state rather than its current-step input).
    ///
    /// Loop-breaking components run before all other signal components each step: their
    /// [`Self::simulate_one_timestep`] must write outputs from internal state only, without
    /// reading inputs. After every component has stepped, [`Self::update_state`] reads the
    /// current-step inputs and stores them for the next step.
    fn breaks_algebraic_loop(&self) -> bool {
        false
    }

    /// Stores current-step inputs into internal state after every component has completed the
    /// time step. Called only when [`Self::breaks_algebraic_loop`] returns `true`.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the state update fails.
    fn update_state(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let _ = (context, ports);
        Ok(())
    }

    /// Performs optional cleanup after the final simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if finalization fails.
    fn finalize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let _ = (context, ports);
        Ok(())
    }
}

/// A discrete Petri-net component.
///
/// Petri-net components evaluate discrete state and token flow across Petri-net ports.
pub trait PetriNetComponent: Debug + Send {
    /// Initializes component state before the first simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if initialization fails.
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Advances the component by one simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the time step fails.
    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector>;

    /// Performs optional cleanup after the final simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if finalization fails.
    fn finalize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let _ = (context, ports);
        Ok(())
    }
}
