//! Canonical Hrafnix-defined global settings for models.

use hrafnix_datastore::compile_time::{GlobalObjectCompileTime, NumberConstraint};
use hrafnix_datastore::definition::GlobalObjectDefinition;
use hrafnix_datastore::frozen::GlobalObjectFrozen;
use hrafnix_datastore::{const_global_object, const_item, const_number_with_units};
use hrafnix_units::UnitId;
use std::sync::LazyLock;

/// Canonical compile-time definition of Hrafnix model global settings.
pub const MODEL_GLOBAL_SETTINGS: GlobalObjectCompileTime = const_global_object!([
    (
        "g_start_time",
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
        "g_stop_time",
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
        "g_time_step",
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

/// Cached default frozen global settings built from [`MODEL_GLOBAL_SETTINGS`].
static DEFAULT_MODEL_GLOBAL_SETTINGS: LazyLock<GlobalObjectFrozen> =
    LazyLock::new(|| GlobalObjectFrozen::new(MODEL_GLOBAL_SETTINGS.into_definition()));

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
mod tests {
    use super::{
        MODEL_GLOBAL_SETTINGS, default_model_global_settings, model_global_settings_definition,
    };
    use hrafnix_datastore::compile_time::ItemCompileTime;
    use hrafnix_expression_engine::prelude::{ExpressionEngine, GlobalObjectInputData};
    use hrafnix_shareable_string::SharedStringStore;
    use hrafnix_translation::generate_translation_map;

    #[test]
    fn canonical_simulation_timing_settings_are_defined_and_evaluate() {
        assert_eq!(MODEL_GLOBAL_SETTINGS.count(), 3);
        let definition = model_global_settings_definition();
        assert!(definition.contains("g_start_time"));
        assert!(definition.contains("g_stop_time"));
        assert!(definition.contains("g_time_step"));

        let defaults = default_model_global_settings();
        assert_eq!(defaults.definition(), &definition);

        let mut engine = ExpressionEngine::new();
        assert!(
            engine
                .evaluate_globals(&GlobalObjectInputData::new(defaults))
                .is_ok()
        );
    }

    #[test]
    fn every_canonical_setting_description_has_a_catalog_translation() {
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
