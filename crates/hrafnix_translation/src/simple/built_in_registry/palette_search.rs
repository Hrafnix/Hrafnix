use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for palette search terms.
pub(super) fn add_palette_search_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "palette_search_amplifier",
        HashMap::from([
            ("en", "Amplifier"),
            ("zh", "放大器"),
            ("de", "Verstärker"),
            ("es", "Amplificador"),
            ("fr", "Amplificateur"),
            ("ja", "増幅器"),
            ("ko", "증폭기"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_search_inverse_tangent",
        HashMap::from([
            ("en", "Inverse tangent"),
            ("zh", "逆正切"),
            ("de", "Inverser Tangens"),
            ("es", "Tangente inversa"),
            ("fr", "Tangente inverse"),
            ("ja", "アークタンジェント"),
            ("ko", "역탄젠트"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_search_inverter",
        HashMap::from([
            ("en", "Inverter"),
            ("zh", "反相器"),
            ("de", "Inverter"),
            ("es", "Inversor"),
            ("fr", "Inverseur"),
            ("ja", "インバータ"),
            ("ko", "인버터"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_search_negation",
        HashMap::from([
            ("en", "Negation"),
            ("zh", "非门"),
            ("de", "Negation"),
            ("es", "Negación"),
            ("fr", "Négation"),
            ("ja", "否定ゲート"),
            ("ko", "부정 게이트"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_search_proportional_integral_derivative",
        HashMap::from([
            ("en", "Proportional integral derivative"),
            ("zh", "比例积分微分"),
            ("de", "Proportional-Integral-Differential"),
            ("es", "Proporcional integral derivativo"),
            ("fr", "Proportionnel intégral dérivé"),
            ("ja", "比例積分微分"),
            ("ko", "비례 적분 미분"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_search_scaling",
        HashMap::from([
            ("en", "Scaling"),
            ("zh", "比例缩放"),
            ("de", "Skalierung"),
            ("es", "Escalado"),
            ("fr", "Mise à l’échelle"),
            ("ja", "スケーリング"),
            ("ko", "스케일링"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_search_trigonometry",
        HashMap::from([
            ("en", "Trigonometry"),
            ("zh", "三角函数"),
            ("de", "Trigonometrie"),
            ("es", "Trigonometría"),
            ("fr", "Trigonométrie"),
            ("ja", "三角関数"),
            ("ko", "삼각함수"),
        ]),
    );
}
