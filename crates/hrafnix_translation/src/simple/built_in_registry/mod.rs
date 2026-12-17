//! Built-in component labels use English strings as keys; palette groups use identifiers.
//!
//! Component macros keep plain strings. Resolve those strings through the generated
//! translation map when displaying component, parameter and port names.

/// Translations for built-in component names.
mod component_names;
/// Translations for built-in parameter and port descriptions.
mod descriptions;
/// Translations for palette plugin and category labels.
mod palette;

use component_names::add_component_names_translation_map;
use descriptions::add_descriptions_translation_map;
use hrafnix_shareable_string::SharedStringTranslationMap;

/// Adds simple translations for built-in component names and metadata labels.
pub(crate) fn add_built_in_registry_translation_map(
    translation_map: &mut SharedStringTranslationMap,
) {
    add_component_names_translation_map(translation_map);
    add_descriptions_translation_map(translation_map);
    palette::add_palette_translations(translation_map);
}
