/// This module contains user-component editing translations.
pub(crate) mod component;
/// This module contains the datastore translation map.
pub(crate) mod datastore;
/// This module contains shared authoring diagnostics.
pub(crate) mod design;
/// This module contains the expression engine translation map.
pub(crate) mod expression_engine;
/// This module contains the file translation map.
pub(crate) mod files;
/// This module contains the model editing translation map.
pub(crate) mod model;
/// This module contains the project translation map.
pub(crate) mod project;

use crate::complex::component::add_component_translation_map;
use crate::complex::datastore::add_datastore_translation_map;
use crate::complex::design::add_design_translation_map;
use crate::complex::expression_engine::add_expression_engine_translation_map;
use crate::complex::files::add_files_translation_map;
use crate::complex::model::add_model_translation_map;
use crate::complex::project::add_project_translation_map;
use hrafnix_shareable_string::SharedStringTranslationMap;

/// Adds complex translations to the provided `SharedStringTranslationMap`.
pub(crate) fn add_complex_translations(translation_map: &mut SharedStringTranslationMap) {
    add_datastore_translation_map(translation_map);
    add_expression_engine_translation_map(translation_map);
    add_files_translation_map(translation_map);
    add_model_translation_map(translation_map);
    add_component_translation_map(translation_map);
    add_design_translation_map(translation_map);
    add_project_translation_map(translation_map);
}
