use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for built-in registry validation messages to the provided translation map.
pub(crate) fn add_built_in_registry_translation_map(
    translation_map: &mut SharedStringTranslationMap,
) {
    translation_map.set_translation_key(
        "built_in_registry_minimum_angle_exceeds_maximum_angle",
        HashMap::from([
            ("en", "Minimum angle must not exceed maximum angle"),
            ("zh", "最小角度不能大于最大角度"),
            (
                "de",
                "Der minimale Winkel darf den maximalen Winkel nicht überschreiten",
            ),
            ("es", "El ángulo mínimo no debe superar el ángulo máximo"),
            ("fr", "L'angle minimal ne doit pas dépasser l'angle maximal"),
            ("ja", "最小角度は最大角度を超えてはなりません"),
            ("ko", "최소 각도는 최대 각도를 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_minimum_position_exceeds_maximum_position",
        HashMap::from([
            ("en", "Minimum position must not exceed maximum position"),
            ("zh", "最小位置不能大于最大位置"),
            (
                "de",
                "Die minimale Position darf die maximale Position nicht überschreiten",
            ),
            (
                "es",
                "La posición mínima no debe superar la posición máxima",
            ),
            (
                "fr",
                "La position minimale ne doit pas dépasser la position maximale",
            ),
            ("ja", "最小位置は最大位置を超えてはなりません"),
            ("ko", "최소 위치는 최대 위치를 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_ball_screw_zero_lead",
        HashMap::from([
            ("en", "Ball screw lead must not be zero"),
            ("zh", "滚珠丝杠导程不得为零"),
            (
                "de",
                "Die Steigung des Kugelgewindetriebs darf nicht null sein",
            ),
            ("es", "El avance del husillo de bolas no puede ser cero"),
            ("fr", "L'avance de la vis à billes ne doit pas être nulle"),
            ("ja", "ボールねじのリードをゼロにすることはできません"),
            ("ko", "볼 스크루의 리드는 0일 수 없습니다"),
        ]),
    );
}
