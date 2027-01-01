//! Shared helpers for integration tests.

#![allow(clippy::panic, clippy::unwrap_used)]

use hrafnix_datastore::editable::ItemEditable;
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, GlobalObjectComputedData, GlobalObjectInputData,
};
use hrafnix_model_settings::{
    START_TIME_KEY, STOP_TIME_KEY, TIME_STEP_KEY, default_model_global_settings,
};

/// Evaluates canonical model global settings with the given timing values (in seconds).
pub(crate) fn evaluated_globals(
    start: &str,
    stop: &str,
    time_step: &str,
) -> GlobalObjectComputedData {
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
