//! Unified simulation component enum wrapping `Q`, `C`, `Signal`, and `PetriNet` trait objects.

use crate::context::{PortData, SimulationContext};
use crate::traits::{CComponent, PetriNetComponent, QComponent, SignalComponent};
use hrafnix_domain::port::PortCausality;
use hrafnix_message::message_collector::MessageCollector;

/// Lightweight classification of a [`SimulationComponent`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimulationComponentKind {
    /// A TLM Q-type component.
    Q,
    /// A TLM C-type component.
    C,
    /// A directional signal component.
    Signal,
    /// A discrete Petri-net component.
    PetriNet,
}

/// A constructed simulation component classified by its execution role.
#[derive(Debug)]
pub enum SimulationComponent {
    /// A Q-type (resistive, inertial, or flow-computing) component.
    Q(Box<dyn QComponent>),
    /// A C-type (capacitive or wave-emitting) component.
    C(Box<dyn CComponent>),
    /// A directional signal-processing component.
    Signal(Box<dyn SignalComponent>),
    /// A discrete Petri-net component.
    PetriNet(Box<dyn PetriNetComponent>),
}

impl SimulationComponent {
    /// Wraps a concrete [`QComponent`] in [`SimulationComponent::Q`].
    #[must_use]
    pub fn from_q<T: QComponent + 'static>(component: T) -> Self {
        Self::Q(Box::new(component))
    }

    /// Wraps a concrete [`CComponent`] in [`SimulationComponent::C`].
    #[must_use]
    pub fn from_c<T: CComponent + 'static>(component: T) -> Self {
        Self::C(Box::new(component))
    }

    /// Wraps a concrete [`SignalComponent`] in [`SimulationComponent::Signal`].
    #[must_use]
    pub fn from_signal<T: SignalComponent + 'static>(component: T) -> Self {
        Self::Signal(Box::new(component))
    }

    /// Wraps a concrete [`PetriNetComponent`] in [`SimulationComponent::PetriNet`].
    #[must_use]
    pub fn from_petri_net<T: PetriNetComponent + 'static>(component: T) -> Self {
        Self::PetriNet(Box::new(component))
    }

    /// Returns the execution classification of this component.
    #[must_use]
    pub const fn kind(&self) -> SimulationComponentKind {
        match self {
            Self::Q(_) => SimulationComponentKind::Q,
            Self::C(_) => SimulationComponentKind::C,
            Self::Signal(_) => SimulationComponentKind::Signal,
            Self::PetriNet(_) => SimulationComponentKind::PetriNet,
        }
    }

    /// Returns whether this component breaks algebraic loops during signal sorting.
    #[must_use]
    pub fn breaks_algebraic_loop(&self) -> bool {
        match self {
            Self::Signal(component) => component.breaks_algebraic_loop(),
            Self::Q(_) | Self::C(_) | Self::PetriNet(_) => false,
        }
    }

    /// Initializes the wrapped component before the first simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the component fails to initialize.
    pub fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        match self {
            Self::Q(component) => component.initialize(context, ports),
            Self::C(component) => component.initialize(context, ports),
            Self::Signal(component) => component.initialize(context, ports),
            Self::PetriNet(component) => component.initialize(context, ports),
        }
    }

    /// Runs optional second-pass TLM initialization for `C` and `Q` components after all
    /// components have completed [`Self::initialize`]. No-op for signal and Petri-net components.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if post-initialization fails.
    pub fn post_initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        match self {
            Self::Q(component) => component.post_initialize(context, ports),
            Self::C(component) => component.post_initialize(context, ports),
            Self::Signal(_) | Self::PetriNet(_) => Ok(()),
        }
    }

    /// Advances the wrapped component by one simulation time step.
    ///
    /// C and Q components may write signal outputs and causal ports matching their phase.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the component fails during the time step.
    pub fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        match self {
            Self::Q(component) => {
                component.simulate_one_timestep(context, &mut ports.for_tlm_step(PortCausality::Q))
            }
            Self::C(component) => {
                component.simulate_one_timestep(context, &mut ports.for_tlm_step(PortCausality::C))
            }
            Self::Signal(component) => component.simulate_one_timestep(context, ports),
            Self::PetriNet(component) => component.simulate_one_timestep(context, ports),
        }
    }

    /// Stores current-step inputs into a loop-breaking component's internal state after all
    /// components complete the time step. No-op for non-signal components.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the state update fails.
    pub fn update_state(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        match self {
            Self::Signal(component) => component.update_state(context, ports),
            Self::Q(_) | Self::C(_) | Self::PetriNet(_) => Ok(()),
        }
    }

    /// Finalizes the wrapped component after the final simulation time step.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the component fails to finalize.
    pub fn finalize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        match self {
            Self::Q(component) => component.finalize(context, ports),
            Self::C(component) => component.finalize(context, ports),
            Self::Signal(component) => component.finalize(context, ports),
            Self::PetriNet(component) => component.finalize(context, ports),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::ComponentPortBindings;
    use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
    use std::sync::{Arc, Mutex};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum LifecycleEvent {
        Initialize,
        Step,
        Finalize,
    }

    #[derive(Debug)]
    struct RecordingComponent {
        events: Arc<Mutex<Vec<LifecycleEvent>>>,
    }

    impl RecordingComponent {
        fn new() -> (Self, Arc<Mutex<Vec<LifecycleEvent>>>) {
            let events = Arc::new(Mutex::new(Vec::new()));
            (
                Self {
                    events: Arc::clone(&events),
                },
                events,
            )
        }

        fn record(&self, event: LifecycleEvent) {
            self.events.lock().unwrap().push(event);
        }
    }

    impl QComponent for RecordingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Initialize);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Step);
            Ok(())
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Finalize);
            Ok(())
        }
    }

    impl CComponent for RecordingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Initialize);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Step);
            Ok(())
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Finalize);
            Ok(())
        }
    }

    impl SignalComponent for RecordingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Initialize);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Step);
            Ok(())
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Finalize);
            Ok(())
        }
    }

    impl PetriNetComponent for RecordingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Initialize);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Step);
            Ok(())
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.record(LifecycleEvent::Finalize);
            Ok(())
        }
    }

    #[derive(Debug)]
    struct FailingComponent;

    impl FailingComponent {
        fn error(key: &'static str) -> MessageCollector {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(MessageLevel::Error, MessageCategory::Component, key).build(),
            );
            errors
        }
    }

    impl QComponent for FailingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("q_init_error"))
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("q_step_error"))
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("q_finalize_error"))
        }
    }

    impl CComponent for FailingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("c_init_error"))
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("c_step_error"))
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("c_finalize_error"))
        }
    }

    impl SignalComponent for FailingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("signal_init_error"))
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("signal_step_error"))
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("signal_finalize_error"))
        }
    }

    impl PetriNetComponent for FailingComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("petri_net_init_error"))
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("petri_net_step_error"))
        }

        fn finalize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Err(Self::error("petri_net_finalize_error"))
        }
    }

    #[test]
    fn simulation_component_dispatches_lifecycle_and_reports_kind() {
        let context = SimulationContext::new(0.0, 0.001, 0.0, 1.0);
        let bindings = ComponentPortBindings::new();
        let mut runtime_nodes = Vec::new();
        let mut ports = PortData::new(&bindings, &mut runtime_nodes);

        let (q_component, q_events) = RecordingComponent::new();
        let (c_component, c_events) = RecordingComponent::new();
        let (signal_component, signal_events) = RecordingComponent::new();
        let (petri_net_component, petri_net_events) = RecordingComponent::new();

        let cases = [
            (
                SimulationComponent::from_q(q_component),
                SimulationComponentKind::Q,
                q_events,
            ),
            (
                SimulationComponent::from_c(c_component),
                SimulationComponentKind::C,
                c_events,
            ),
            (
                SimulationComponent::from_signal(signal_component),
                SimulationComponentKind::Signal,
                signal_events,
            ),
            (
                SimulationComponent::from_petri_net(petri_net_component),
                SimulationComponentKind::PetriNet,
                petri_net_events,
            ),
        ];

        for (mut component, expected_kind, events) in cases {
            assert_eq!(component.kind(), expected_kind);
            assert!(component.initialize(&context, &mut ports).is_ok());
            assert!(
                component
                    .simulate_one_timestep(&context, &mut ports)
                    .is_ok()
            );
            assert!(component.finalize(&context, &mut ports).is_ok());
            assert_eq!(
                *events.lock().unwrap(),
                vec![
                    LifecycleEvent::Initialize,
                    LifecycleEvent::Step,
                    LifecycleEvent::Finalize,
                ]
            );
        }
    }

    #[test]
    fn simulation_component_propagates_lifecycle_errors() {
        let context = SimulationContext::new(0.0, 0.001, 0.0, 1.0);
        let bindings = ComponentPortBindings::new();
        let mut runtime_nodes = Vec::new();
        let mut ports = PortData::new(&bindings, &mut runtime_nodes);

        let cases = [
            (
                SimulationComponent::from_q(FailingComponent),
                "q_init_error",
                "q_step_error",
                "q_finalize_error",
            ),
            (
                SimulationComponent::from_c(FailingComponent),
                "c_init_error",
                "c_step_error",
                "c_finalize_error",
            ),
            (
                SimulationComponent::from_signal(FailingComponent),
                "signal_init_error",
                "signal_step_error",
                "signal_finalize_error",
            ),
            (
                SimulationComponent::from_petri_net(FailingComponent),
                "petri_net_init_error",
                "petri_net_step_error",
                "petri_net_finalize_error",
            ),
        ];

        for (mut component, init_key, step_key, finalize_key) in cases {
            let init_errors = component.initialize(&context, &mut ports).unwrap_err();
            assert_eq!(init_errors.len(), 1);
            assert_eq!(
                init_errors.first().unwrap().translate_data().message_key(),
                init_key
            );

            let step_errors = component
                .simulate_one_timestep(&context, &mut ports)
                .unwrap_err();
            assert_eq!(step_errors.len(), 1);
            assert_eq!(
                step_errors.first().unwrap().translate_data().message_key(),
                step_key
            );

            let finalize_errors = component.finalize(&context, &mut ports).unwrap_err();
            assert_eq!(finalize_errors.len(), 1);
            assert_eq!(
                finalize_errors
                    .first()
                    .unwrap()
                    .translate_data()
                    .message_key(),
                finalize_key
            );
        }
    }
}
