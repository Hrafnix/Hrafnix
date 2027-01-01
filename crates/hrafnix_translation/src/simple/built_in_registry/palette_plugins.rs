use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for palette plugin labels.
pub(super) fn add_palette_plugins_translation_map(
    translation_map: &mut SharedStringTranslationMap,
) {
    translation_map.set_translation_key(
        "palette_plugin_electric",
        HashMap::from([
            ("en", "Electric"),
            ("zh", "电气"),
            ("de", "Elektrik"),
            ("es", "Eléctrica"),
            ("fr", "Électrique"),
            ("ja", "電気"),
            ("ko", "전기"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_plugin_hydraulic",
        HashMap::from([
            ("en", "Hydraulic"),
            ("zh", "液压"),
            ("de", "Hydraulik"),
            ("es", "Hidráulica"),
            ("fr", "Hydraulique"),
            ("ja", "油圧"),
            ("ko", "유압"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_plugin_mechanical",
        HashMap::from([
            ("en", "Mechanical"),
            ("zh", "机械"),
            ("de", "Mechanik"),
            ("es", "Mecánica"),
            ("fr", "Mécanique"),
            ("ja", "機械"),
            ("ko", "기계"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_plugin_petri_net",
        HashMap::from([
            ("en", "Petri Net"),
            ("zh", "Petri网"),
            ("de", "Petri-Netz"),
            ("es", "Red de Petri"),
            ("fr", "Réseau de Petri"),
            ("ja", "ペトリネット"),
            ("ko", "페트리 넷"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_plugin_pneumatic",
        HashMap::from([
            ("en", "Pneumatic"),
            ("zh", "气动"),
            ("de", "Pneumatik"),
            ("es", "Neumática"),
            ("fr", "Pneumatique"),
            ("ja", "空気圧"),
            ("ko", "공압"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_plugin_signal",
        HashMap::from([
            ("en", "Signal"),
            ("zh", "信号"),
            ("de", "Signal"),
            ("es", "Señal"),
            ("fr", "Signal"),
            ("ja", "信号"),
            ("ko", "신호"),
        ]),
    );
}
