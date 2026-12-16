/// Electric components.
pub mod electric;
/// Hydraulic components.
pub mod hydraulic;
/// Mechanical components.
pub mod mechanical;
/// Pneumatic components.
pub mod pneumatic;
/// Signal-processing components.
pub mod signal;

/// Dummy components registered only in internal unit tests.
#[cfg(test)]
pub(crate) mod test;

// Component modules are reached through their plugin paths
// (`components::<plugin>::<component>_v1`); flat re-exports would be
// ambiguous now that several plugins share component names.
