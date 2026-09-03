//! Built-in component names use their English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for built-in component names.
pub(super) fn add_component_names_translation_map(
    translation_map: &mut SharedStringTranslationMap,
) {
    translation_map.set_translation_key(
        "Fixed support",
        HashMap::from([
            ("en", "Fixed support"),
            ("zh", "固定支座"),
            ("de", "Festlager"),
            ("es", "Soporte fijo"),
            ("fr", "Support fixe"),
            ("ja", "固定支持"),
            ("ko", "고정 지지대"),
        ]),
    );
    translation_map.set_translation_key(
        "Gain",
        HashMap::from([
            ("en", "Gain"),
            ("zh", "增益"),
            ("de", "Verstärkung"),
            ("es", "Ganancia"),
            ("fr", "Gain"),
            ("ja", "ゲイン"),
            ("ko", "게인"),
        ]),
    );
    translation_map.set_translation_key(
        "Linear spring",
        HashMap::from([
            ("en", "Linear spring"),
            ("zh", "线性弹簧"),
            ("de", "Lineare Feder"),
            ("es", "Resorte lineal"),
            ("fr", "Ressort linéaire"),
            ("ja", "線形ばね"),
            ("ko", "선형 스프링"),
        ]),
    );
    translation_map.set_translation_key(
        "Mass",
        HashMap::from([
            ("en", "Mass"),
            ("zh", "质量"),
            ("de", "Masse"),
            ("es", "Masa"),
            ("fr", "Masse"),
            ("ja", "質量"),
            ("ko", "질량"),
        ]),
    );
}
