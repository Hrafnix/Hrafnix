use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for palette plugin and category labels.
pub(super) fn add_palette_translations(translation_map: &mut SharedStringTranslationMap) {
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
            ("zh", "彼得里网"),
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
    translation_map.set_translation_key(
        "palette_category_actuators",
        HashMap::from([
            ("en", "Actuators"),
            ("zh", "执行器"),
            ("de", "Aktoren"),
            ("es", "Actuadores"),
            ("fr", "Actionneurs"),
            ("ja", "アクチュエータ"),
            ("ko", "액추에이터"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_connections_and_boundaries",
        HashMap::from([
            ("en", "Connections & Boundaries"),
            ("zh", "连接与边界"),
            ("de", "Verbindungen und Randbedingungen"),
            ("es", "Conexiones y condiciones de contorno"),
            ("fr", "Connexions et conditions aux limites"),
            ("ja", "接続と境界条件"),
            ("ko", "연결 및 경계 조건"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_control_and_conversion",
        HashMap::from([
            ("en", "Control & Conversion"),
            ("zh", "控制与转换"),
            ("de", "Steuerung und Umwandlung"),
            ("es", "Control y conversión"),
            ("fr", "Commande et conversion"),
            ("ja", "制御と変換"),
            ("ko", "제어 및 변환"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_filters_and_control",
        HashMap::from([
            ("en", "Filters & Control"),
            ("zh", "滤波与控制"),
            ("de", "Filter und Regelung"),
            ("es", "Filtros y control"),
            ("fr", "Filtres et régulation"),
            ("ja", "フィルターと制御"),
            ("ko", "필터 및 제어"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_flow_paths",
        HashMap::from([
            ("en", "Flow Paths"),
            ("zh", "流路"),
            ("de", "Strömungswege"),
            ("es", "Vías de flujo"),
            ("fr", "Voies d’écoulement"),
            ("ja", "流路"),
            ("ko", "유로"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_inertia",
        HashMap::from([
            ("en", "Inertia"),
            ("zh", "惯性"),
            ("de", "Trägheit"),
            ("es", "Inercia"),
            ("fr", "Inertie"),
            ("ja", "慣性"),
            ("ko", "관성"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_logic",
        HashMap::from([
            ("en", "Logic"),
            ("zh", "逻辑"),
            ("de", "Logik"),
            ("es", "Lógica"),
            ("fr", "Logique"),
            ("ja", "論理"),
            ("ko", "논리"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_math",
        HashMap::from([
            ("en", "Math"),
            ("zh", "数学"),
            ("de", "Mathematik"),
            ("es", "Matemáticas"),
            ("fr", "Mathématiques"),
            ("ja", "数学"),
            ("ko", "수학"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_monitoring",
        HashMap::from([
            ("en", "Monitoring"),
            ("zh", "监测"),
            ("de", "Überwachung"),
            ("es", "Monitorización"),
            ("fr", "Surveillance"),
            ("ja", "監視"),
            ("ko", "모니터링"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_passive_elements",
        HashMap::from([
            ("en", "Passive Elements"),
            ("zh", "无源元件"),
            ("de", "Passive Bauelemente"),
            ("es", "Elementos pasivos"),
            ("fr", "Éléments passifs"),
            ("ja", "受動素子"),
            ("ko", "수동 소자"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_pumps",
        HashMap::from([
            ("en", "Pumps"),
            ("zh", "泵"),
            ("de", "Pumpen"),
            ("es", "Bombas"),
            ("fr", "Pompes"),
            ("ja", "ポンプ"),
            ("ko", "펌프"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_routing",
        HashMap::from([
            ("en", "Routing"),
            ("zh", "路径选择"),
            ("de", "Verzweigungen"),
            ("es", "Enrutamiento"),
            ("fr", "Routage"),
            ("ja", "経路制御"),
            ("ko", "경로 제어"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_sensors",
        HashMap::from([
            ("en", "Sensors"),
            ("zh", "传感器"),
            ("de", "Sensoren"),
            ("es", "Sensores"),
            ("fr", "Capteurs"),
            ("ja", "センサー"),
            ("ko", "센서"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_signal_shaping",
        HashMap::from([
            ("en", "Signal Shaping"),
            ("zh", "信号整形"),
            ("de", "Signalformung"),
            ("es", "Conformación de señales"),
            ("fr", "Mise en forme du signal"),
            ("ja", "信号整形"),
            ("ko", "신호 성형"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_sources",
        HashMap::from([
            ("en", "Sources"),
            ("zh", "源"),
            ("de", "Quellen"),
            ("es", "Fuentes"),
            ("fr", "Sources"),
            ("ja", "ソース"),
            ("ko", "소스"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_springs",
        HashMap::from([
            ("en", "Springs"),
            ("zh", "弹簧"),
            ("de", "Federn"),
            ("es", "Resortes"),
            ("fr", "Ressorts"),
            ("ja", "ばね"),
            ("ko", "스프링"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_states",
        HashMap::from([
            ("en", "States"),
            ("zh", "状态"),
            ("de", "Zustände"),
            ("es", "Estados"),
            ("fr", "États"),
            ("ja", "状態"),
            ("ko", "상태"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_storage",
        HashMap::from([
            ("en", "Storage"),
            ("zh", "储存"),
            ("de", "Speicher"),
            ("es", "Almacenamiento"),
            ("fr", "Stockage"),
            ("ja", "貯蔵"),
            ("ko", "저장"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_timing_and_routing",
        HashMap::from([
            ("en", "Timing & Routing"),
            ("zh", "定时与路由"),
            ("de", "Zeitverhalten und Signalführung"),
            ("es", "Temporización y enrutamiento"),
            ("fr", "Temporisation et routage"),
            ("ja", "タイミングと経路制御"),
            ("ko", "타이밍 및 경로 제어"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_transitions",
        HashMap::from([
            ("en", "Transitions"),
            ("zh", "变迁"),
            ("de", "Transitionen"),
            ("es", "Transiciones"),
            ("fr", "Transitions"),
            ("ja", "トランジション"),
            ("ko", "전이"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_transmissions",
        HashMap::from([
            ("en", "Transmissions"),
            ("zh", "传动机构"),
            ("de", "Getriebe"),
            ("es", "Transmisiones"),
            ("fr", "Transmissions"),
            ("ja", "伝達機構"),
            ("ko", "동력 전달 장치"),
        ]),
    );
    translation_map.set_translation_key(
        "palette_category_valves",
        HashMap::from([
            ("en", "Valves"),
            ("zh", "阀门"),
            ("de", "Ventile"),
            ("es", "Válvulas"),
            ("fr", "Vannes"),
            ("ja", "バルブ"),
            ("ko", "밸브"),
        ]),
    );
}
