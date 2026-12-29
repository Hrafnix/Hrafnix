//! Canonical Hrafnix-defined global settings for models.

use hrafnix_datastore::compile_time::{
    ConstraintObjectCompileTime, GlobalObjectCompileTime, NumberConstraint,
};
use hrafnix_datastore::definition::{ConstraintObjectDefinition, GlobalObjectDefinition};
use hrafnix_datastore::frozen::GlobalObjectFrozen;
use hrafnix_datastore::prelude::global_key;
use hrafnix_datastore::{
    const_constraint, const_constraint_object, const_global_object, const_item,
    const_number_with_units,
};
use hrafnix_units::UnitId;
use std::sync::LazyLock;

/// Canonical global setting key for simulation start time.
pub const START_TIME_KEY: &str = "g_start_time";
/// Canonical global setting key for simulation stop time.
pub const STOP_TIME_KEY: &str = "g_stop_time";
/// Canonical global setting key for simulation fixed time step.
pub const TIME_STEP_KEY: &str = "g_time_step";

/// Canonical compile-time definition of Hrafnix model global settings.
pub const MODEL_GLOBAL_SETTINGS: GlobalObjectCompileTime = const_global_object!(&[
    (
        global_key!(START_TIME_KEY),
        const_item!(
            number_with_units = const_number_with_units!(
                "Simulation start time",
                UnitId::Time_Second,
                constraint = NumberConstraint::min(0.0, true),
                default = "0.0"
            )
        ),
    ),
    (
        global_key!(STOP_TIME_KEY),
        const_item!(
            number_with_units = const_number_with_units!(
                "Simulation stop time",
                UnitId::Time_Second,
                constraint = NumberConstraint::min(0.0, false),
                default = "10.0"
            )
        ),
    ),
    (
        global_key!(TIME_STEP_KEY),
        const_item!(
            number_with_units = const_number_with_units!(
                "Simulation time step",
                UnitId::Time_Second,
                constraint = NumberConstraint::min(0.0, false),
                default = "0.001"
            )
        ),
    ),
]);

/// Canonical compile-time declarative constraints for Hrafnix model global settings.
pub const MODEL_GLOBAL_SETTINGS_CONSTRAINTS: ConstraintObjectCompileTime =
    const_constraint_object!([
        const_constraint!(
            "g_start_time < g_stop_time",
            "model_settings_start_time_not_before_stop_time"
        ),
        const_constraint!(
            "g_start_time < g_stop_time && approx_le(g_time_step, g_stop_time - g_start_time)",
            "model_settings_time_step_exceeds_duration"
        ),
        const_constraint!("g_time_step > 0.0", "model_settings_time_step_not_positive"),
    ]);

/// Cached default frozen global settings built from [`MODEL_GLOBAL_SETTINGS`].
static DEFAULT_MODEL_GLOBAL_SETTINGS: LazyLock<GlobalObjectFrozen> =
    LazyLock::new(|| GlobalObjectFrozen::new(MODEL_GLOBAL_SETTINGS.into_definition()));

/// Cached runtime constraint definitions built from [`MODEL_GLOBAL_SETTINGS_CONSTRAINTS`].
static MODEL_GLOBAL_SETTINGS_CONSTRAINTS_DEFINITION: LazyLock<ConstraintObjectDefinition> =
    LazyLock::new(|| MODEL_GLOBAL_SETTINGS_CONSTRAINTS.into_definition());

/// Builds a runtime definition of Hrafnix's canonical model global settings.
#[must_use]
pub fn model_global_settings_definition() -> GlobalObjectDefinition {
    MODEL_GLOBAL_SETTINGS.into_definition()
}

/// Returns a reference to Hrafnix's canonical default model global settings.
#[must_use]
pub fn default_model_global_settings() -> &'static GlobalObjectFrozen {
    &DEFAULT_MODEL_GLOBAL_SETTINGS
}

/// Returns a reference to Hrafnix's canonical model global settings constraints.
#[must_use]
pub fn model_global_settings_constraints() -> &'static ConstraintObjectDefinition {
    &MODEL_GLOBAL_SETTINGS_CONSTRAINTS_DEFINITION
}

/// Reconciles `settings` onto Hrafnix's canonical model global settings definition.
///
/// Returns a clone of `settings` when its definition already matches the canonical
/// definition, preserving project-interned string identities. Otherwise, preserves
/// merge-compatible values from `settings`, fills missing canonical settings with
/// their defaults, and drops non-canonical keys.
#[must_use]
pub fn reconcile_model_global_settings(settings: &GlobalObjectFrozen) -> GlobalObjectFrozen {
    let default_settings = default_model_global_settings();
    if settings.definition() == default_settings.definition() {
        return settings.clone();
    }
    let mut canonical = default_settings.clone();
    canonical.merge_from(settings);
    canonical
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{
        MODEL_GLOBAL_SETTINGS, MODEL_GLOBAL_SETTINGS_CONSTRAINTS, default_model_global_settings,
        model_global_settings_constraints, model_global_settings_definition,
    };
    use hrafnix_datastore::compile_time::ItemCompileTime;
    use hrafnix_datastore::definition::{GlobalObjectDefinition, NumberWithUnitsDefinition};
    use hrafnix_datastore::editable::ItemEditable;
    use hrafnix_datastore::frozen::GlobalObjectFrozen;
    use hrafnix_datastore::prelude::global_key;
    use hrafnix_expression_engine::prelude::{
        ConstraintMessages, ExpressionEngine, GlobalObjectInputData,
    };
    use hrafnix_message::message_collector::MessageCollector;
    use hrafnix_message::path::Path;
    use hrafnix_shareable_string::SharedStringStore;
    use hrafnix_translation::generate_translation_map;
    use hrafnix_units::UnitId;

    fn evaluate_model_settings_constraints(engine: &ExpressionEngine) -> MessageCollector {
        engine.evaluate_global_constraints(
            model_global_settings_constraints(),
            ConstraintMessages::TranslationKeys,
            &Path::new("global_settings").with_segment("constraints"),
        )
    }

    #[test]
    fn canonical_simulation_timing_settings_are_defined_and_evaluate() {
        assert_eq!(MODEL_GLOBAL_SETTINGS.count(), 3);
        assert_eq!(MODEL_GLOBAL_SETTINGS_CONSTRAINTS.count(), 3);
        let definition = model_global_settings_definition();
        assert!(definition.contains("g_start_time"));
        assert!(definition.contains("g_stop_time"));
        assert!(definition.contains("g_time_step"));

        let defaults = default_model_global_settings();
        assert_eq!(defaults.definition(), &definition);

        let mut engine = ExpressionEngine::new();
        let messages = engine.evaluate_globals(&GlobalObjectInputData::new(defaults));
        assert!(messages.is_empty(), "{messages:?}");
        assert!(evaluate_model_settings_constraints(&engine).is_empty());
    }

    #[test]
    fn canonical_constraints_reject_invalid_timing_relationships() {
        let mut equal_bounds = default_model_global_settings().thaw();
        equal_bounds
            .edit_item("g_start_time", |item| {
                let ItemEditable::NumberWithUnits(number) = item else {
                    panic!("expected number with units");
                };
                number.set("1000.0");
                number.set_units(UnitId::Time_Millisecond.string_id());
                Ok(())
            })
            .unwrap();
        equal_bounds
            .edit_item("g_stop_time", |item| {
                let ItemEditable::NumberWithUnits(number) = item else {
                    panic!("expected number with units");
                };
                number.set("1.0");
                Ok(())
            })
            .unwrap();

        let mut engine = ExpressionEngine::new();
        let messages = engine.evaluate_globals(&GlobalObjectInputData::new(&equal_bounds.freeze()));
        assert!(messages.is_empty(), "{messages:?}");
        let errors = evaluate_model_settings_constraints(&engine);
        let keys: Vec<_> = errors
            .iter()
            .map(|msg| msg.translate_data().message_key().as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "model_settings_start_time_not_before_stop_time",
                "model_settings_time_step_exceeds_duration",
            ]
        );

        let mut oversized_step = default_model_global_settings().thaw();
        oversized_step
            .edit_item("g_start_time", |item| {
                let ItemEditable::NumberWithUnits(number) = item else {
                    panic!("expected number with units");
                };
                number.set("2.0");
                Ok(())
            })
            .unwrap();
        oversized_step
            .edit_item("g_stop_time", |item| {
                let ItemEditable::NumberWithUnits(number) = item else {
                    panic!("expected number with units");
                };
                number.set("3.0");
                Ok(())
            })
            .unwrap();
        oversized_step
            .edit_item("g_time_step", |item| {
                let ItemEditable::NumberWithUnits(number) = item else {
                    panic!("expected number with units");
                };
                number.set("1500.0");
                number.set_units(UnitId::Time_Millisecond.string_id());
                Ok(())
            })
            .unwrap();

        let mut engine = ExpressionEngine::new();
        let messages =
            engine.evaluate_globals(&GlobalObjectInputData::new(&oversized_step.freeze()));
        assert!(messages.is_empty(), "{messages:?}");
        let errors = evaluate_model_settings_constraints(&engine);
        let keys: Vec<_> = errors
            .iter()
            .map(|msg| msg.translate_data().message_key().as_str())
            .collect();
        assert_eq!(keys, vec!["model_settings_time_step_exceeds_duration"]);
    }

    #[test]
    fn model_constraints_reject_nonpositive_time_steps_without_field_bounds() {
        for step in ["0.0", "-1.0"] {
            let globals = GlobalObjectFrozen::new(
                GlobalObjectDefinition::builder()
                    .with(
                        global_key!("g_start_time"),
                        NumberWithUnitsDefinition::new_with_default(
                            "Start",
                            "0.0",
                            UnitId::Time_Second,
                        ),
                    )
                    .with(
                        global_key!("g_stop_time"),
                        NumberWithUnitsDefinition::new_with_default(
                            "Stop",
                            "1.0",
                            UnitId::Time_Second,
                        ),
                    )
                    .with(
                        global_key!("g_time_step"),
                        NumberWithUnitsDefinition::new_with_default(
                            "Step",
                            step,
                            UnitId::Time_Millisecond,
                        ),
                    )
                    .finish(),
            );
            let mut engine = ExpressionEngine::new();
            let messages = engine.evaluate_globals(&GlobalObjectInputData::new(&globals));
            assert!(messages.is_empty(), "{messages:?}");
            let errors = evaluate_model_settings_constraints(&engine);
            let keys: Vec<_> = errors
                .iter()
                .map(|msg| msg.translate_data().message_key().as_str())
                .collect();
            assert_eq!(keys, vec!["model_settings_time_step_not_positive"]);
        }
    }

    #[test]
    fn time_step_tolerates_rounding_at_the_duration_boundary() {
        let mut globals = default_model_global_settings().thaw();
        let mut engine = ExpressionEngine::new();
        for (start, stop, step, exceeds_duration) in [
            ("0.2", "0.3", "0.1", false),
            ("0.2", "0.3", "0.100000000001", true),
            ("10.0", "10.1", "0.1", false),
            ("10.0", "10.1", "0.100000000001", true),
            ("10.0", "10.0", "0.0000000000000001", true),
            ("4503599627370496.0", "4503599627370497.0", "2.0", true),
        ] {
            for (key, value) in [
                ("g_start_time", start),
                ("g_stop_time", stop),
                ("g_time_step", step),
            ] {
                globals
                    .edit_item(key, |item| {
                        let ItemEditable::NumberWithUnits(number) = item else {
                            panic!("expected number with units");
                        };
                        number.set(value);
                        Ok(())
                    })
                    .unwrap();
            }
            let messages = engine.evaluate_globals(&GlobalObjectInputData::new(&globals.freeze()));
            assert!(messages.is_empty(), "{messages:?}");
            let errors = evaluate_model_settings_constraints(&engine);
            let has_step_error = errors.iter().any(|message| {
                message.translate_data().message_key()
                    == "model_settings_time_step_exceeds_duration"
            });
            assert_eq!(
                has_step_error, exceeds_duration,
                "start={start}, stop={stop}, step={step}: {errors:?}"
            );
            if !exceeds_duration {
                assert!(errors.is_empty(), "{errors:?}");
            }
        }
    }

    #[test]
    fn every_canonical_setting_description_and_constraint_has_a_catalog_translation() {
        let map = generate_translation_map(&SharedStringStore::new());
        for (_, item) in MODEL_GLOBAL_SETTINGS.iter() {
            let description = match item {
                ItemCompileTime::Boolean(value) => value.description(),
                ItemCompileTime::Choice(value) => value.description(),
                ItemCompileTime::File(value) => value.description(),
                ItemCompileTime::Folder(value) => value.description(),
                ItemCompileTime::Integer(value) => value.description(),
                ItemCompileTime::Map(value) => value.description(),
                ItemCompileTime::Number(value) => value.description(),
                ItemCompileTime::NumberWithUnits(value) => value.description(),
                ItemCompileTime::Separator(value) => value.description(),
                ItemCompileTime::String(value) => value.description(),
                ItemCompileTime::Table(value) => value.description(),
                ItemCompileTime::TableWithUnits(value) => value.description(),
                ItemCompileTime::Unit(value) => value.description(),
            };
            assert!(
                map.contains_key(description),
                "missing translation key {description:?}"
            );
        }
        for constraint in MODEL_GLOBAL_SETTINGS_CONSTRAINTS.iter() {
            assert!(
                map.contains_key(constraint.message()),
                "missing translation key {:?}",
                constraint.message()
            );
        }
    }

    #[test]
    fn reconcile_preserves_interned_strings_when_definition_is_already_canonical() {
        let store = SharedStringStore::new();
        let mut settings = default_model_global_settings().clone();
        settings.launder(&store);

        let reconciled = super::reconcile_model_global_settings(&settings);
        for (key, _) in reconciled.iter() {
            assert!(key.as_shareable_string().ptr_eq(&store.get(key.as_str())));
        }
    }
}
