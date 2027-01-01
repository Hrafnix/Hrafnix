use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for canonical model global settings validation messages.
pub(crate) fn add_model_settings_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "model_settings_start_time_not_before_stop_time",
        HashMap::from([
            (
                "en",
                "Simulation start time must be less than simulation stop time",
            ),
            ("zh", "模拟开始时间必须小于模拟停止时间"),
            (
                "de",
                "Die Simulationsstartzeit muss kleiner als die Simulationsendzeit sein",
            ),
            (
                "es",
                "El tiempo de inicio de la simulación debe ser menor que el tiempo de finalización",
            ),
            (
                "fr",
                "Le temps de début de simulation doit être inférieur au temps de fin de simulation",
            ),
            (
                "ja",
                "シミュレーション開始時刻は終了時刻より前でなければなりません",
            ),
            ("ko", "시뮬레이션 시작 시간은 종료 시간보다 작아야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "model_settings_time_step_exceeds_duration",
        HashMap::from([
            (
                "en",
                "Simulation time step must not exceed the simulation duration",
            ),
            ("zh", "模拟时间步长不能大于模拟持续时间"),
            (
                "de",
                "Der Simulationszeitschritt darf die Simulationsdauer nicht überschreiten",
            ),
            (
                "es",
                "El paso de tiempo de la simulación no debe superar la duración de la simulación",
            ),
            (
                "fr",
                "Le pas de temps de simulation ne doit pas dépasser la durée de la simulation",
            ),
            (
                "ja",
                "シミュレーション時間刻みはシミュレーション期間を超えてはなりません",
            ),
            (
                "ko",
                "시뮬레이션 시간 간격은 시뮬레이션 기간을 초과할 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "model_settings_time_step_not_positive",
        HashMap::from([
            ("en", "Simulation time step must be greater than zero"),
            ("zh", "模拟时间步长必须大于零"),
            ("de", "Der Simulationszeitschritt muss größer als null sein"),
            (
                "es",
                "El paso de tiempo de la simulación debe ser mayor que cero",
            ),
            (
                "fr",
                "Le pas de temps de simulation doit être supérieur à zéro",
            ),
            (
                "ja",
                "シミュレーション時間刻みはゼロより大きくなければなりません",
            ),
            ("ko", "시뮬레이션 시간 간격은 0보다 커야 합니다"),
        ]),
    );
}
