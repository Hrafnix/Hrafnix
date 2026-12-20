/// This module contains built-in component label translations.
pub(crate) mod built_in_registry;
/// This module contains Hrafnix command-line translations.
pub(crate) mod hrafnix;
/// This module contains canonical model global setting translations.
pub(crate) mod model_settings;

use crate::simple::built_in_registry::add_built_in_registry_translation_map;
use crate::simple::hrafnix::add_hrafnix_translation_map;
use crate::simple::model_settings::add_model_settings_translation_map;
use hrafnix_shareable_string::SharedStringTranslationMap;

/// Adds simple translations to the provided `SharedStringTranslationMap`.
pub(crate) fn add_simple_translations(translation_map: &mut SharedStringTranslationMap) {
    add_built_in_registry_translation_map(translation_map);
    add_hrafnix_translation_map(translation_map);
    add_model_settings_translation_map(translation_map);
}
