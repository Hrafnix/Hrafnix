//! Model global setting descriptions use English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for canonical model global setting descriptions.
pub(crate) fn add_model_settings_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "Simulation start time",
        HashMap::from([
            ("en", "Simulation start time"),
            ("zh", "仿真开始时间"),
            ("de", "Simulationsstartzeit"),
            ("es", "Tiempo de inicio de la simulación"),
            ("fr", "Temps de début de simulation"),
            ("ja", "シミュレーション開始時刻"),
            ("ko", "시뮬레이션 시작 시간"),
        ]),
    );
    translation_map.set_translation_key(
        "Simulation stop time",
        HashMap::from([
            ("en", "Simulation stop time"),
            ("zh", "仿真结束时间"),
            ("de", "Simulationsendzeit"),
            ("es", "Tiempo de finalización de la simulación"),
            ("fr", "Temps de fin de simulation"),
            ("ja", "シミュレーション終了時刻"),
            ("ko", "시뮬레이션 종료 시간"),
        ]),
    );
    translation_map.set_translation_key(
        "Simulation time step",
        HashMap::from([
            ("en", "Simulation time step"),
            ("zh", "仿真时间步长"),
            ("de", "Simulationszeitschritt"),
            ("es", "Paso de tiempo de la simulación"),
            ("fr", "Pas de temps de simulation"),
            ("ja", "シミュレーション時間刻み"),
            ("ko", "시뮬레이션 시간 간격"),
        ]),
    );
}
