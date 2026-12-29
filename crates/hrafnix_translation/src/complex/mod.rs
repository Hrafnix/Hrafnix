/// This module contains built-in registry validation translations.
pub(crate) mod built_in_registry;
/// This module contains the datastore translation map.
pub(crate) mod datastore;
/// This module contains design translations for models, components, and projects.
pub(crate) mod design;
/// This module contains the expression engine translation map.
pub(crate) mod expression_engine;
/// This module contains the file translation map.
pub(crate) mod files;
/// This module contains key validation translations.
pub(crate) mod keys;
/// This module contains canonical model global settings validation translations.
pub(crate) mod model_settings;
/// This module contains simulation model construction and port access translations.
pub(crate) mod simulation;

use crate::complex::built_in_registry::add_built_in_registry_translation_map;
use crate::complex::datastore::add_datastore_translation_map;
use crate::complex::design::add_design_translation_map;
use crate::complex::expression_engine::add_expression_engine_translation_map;
use crate::complex::files::add_files_translation_map;
use crate::complex::keys::add_keys_translation_map;
use crate::complex::model_settings::add_model_settings_translation_map;
use crate::complex::simulation::add_simulation_translation_map;
use hrafnix_shareable_string::SharedStringTranslationMap;

/// Adds complex translations to the provided `SharedStringTranslationMap`.
pub(crate) fn add_complex_translations(translation_map: &mut SharedStringTranslationMap) {
    add_built_in_registry_translation_map(translation_map);
    add_datastore_translation_map(translation_map);
    add_expression_engine_translation_map(translation_map);
    add_files_translation_map(translation_map);
    add_keys_translation_map(translation_map);
    add_design_translation_map(translation_map);
    add_model_settings_translation_map(translation_map);
    add_simulation_translation_map(translation_map);
}
