use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for simulation model construction and port access messages.
pub(crate) fn add_simulation_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "simulation_node_endpoint_missing",
        HashMap::from([
            (
                "en",
                "Connected port '%{port}' does not exist on the component",
            ),
            ("zh", "组件上不存在已连接的端口“%{port}”"),
            (
                "de",
                "Der verbundene Port '%{port}' existiert nicht an der Komponente",
            ),
            (
                "es",
                "El puerto conectado «%{port}» no existe en el componente",
            ),
            (
                "fr",
                "Le port connecté « %{port} » n’existe pas sur le composant",
            ),
            (
                "ja",
                "接続されたポート「%{port}」はコンポーネントに存在しません",
            ),
            (
                "ko",
                "연결된 포트 '%{port}'가 구성 요소에 존재하지 않습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_unknown_type",
        HashMap::from([
            (
                "en",
                "Port '%{port}' has an unknown type and cannot be simulated",
            ),
            ("zh", "端口“%{port}”的类型未知，无法仿真"),
            (
                "de",
                "Port '%{port}' hat einen unbekannten Typ und kann nicht simuliert werden",
            ),
            (
                "es",
                "El puerto «%{port}» tiene un tipo desconocido y no se puede simular",
            ),
            (
                "fr",
                "Le port « %{port} » a un type inconnu et ne peut pas être simulé",
            ),
            (
                "ja",
                "ポート「%{port}」の型が不明なため、シミュレーションできません",
            ),
            (
                "ko",
                "포트 '%{port}'의 유형을 알 수 없어 시뮬레이션할 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_node_kind_mismatch",
        HashMap::from([
            (
                "en",
                "Simulation node domain mismatch: expected '%{expected}', got '%{actual}'",
            ),
            ("zh", "仿真节点域不匹配：应为“%{expected}”，实际为“%{actual}”"),
            (
                "de",
                "Domänenkonflikt des Simulationsknotens: erwartet '%{expected}', erhalten '%{actual}'",
            ),
            (
                "es",
                "Dominio de nodo de simulación incompatible: se esperaba «%{expected}», se obtuvo «%{actual}»",
            ),
            (
                "fr",
                "Domaine de nœud de simulation incompatible : « %{expected} » attendu, « %{actual} » obtenu",
            ),
            (
                "ja",
                "シミュレーションノードのドメインが一致しません：期待値「%{expected}」、実際「%{actual}」",
            ),
            (
                "ko",
                "시뮬레이션 노드 도메인 불일치: 예상 '%{expected}', 실제 '%{actual}'",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_unknown",
        HashMap::from([
            ("en", "Unknown simulation port '%{port}'"),
            ("zh", "未知的仿真端口“%{port}”"),
            ("de", "Unbekannter Simulationsport '%{port}'"),
            ("es", "Puerto de simulación desconocido «%{port}»"),
            ("fr", "Port de simulation inconnu « %{port} »"),
            ("ja", "不明なシミュレーションポート「%{port}」"),
            ("ko", "알 수 없는 시뮬레이션 포트 '%{port}'"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_not_single",
        HashMap::from([
            (
                "en",
                "Simulation port '%{port}' is a multiport, not a single port",
            ),
            ("zh", "仿真端口“%{port}”是多端口，而不是单端口"),
            (
                "de",
                "Simulationsport '%{port}' ist ein Mehrfachport, kein Einzelport",
            ),
            (
                "es",
                "El puerto de simulación «%{port}» es un multipuerto, no un puerto único",
            ),
            (
                "fr",
                "Le port de simulation « %{port} » est un multiport, pas un port unique",
            ),
            (
                "ja",
                "シミュレーションポート「%{port}」は単一ポートではなくマルチポートです",
            ),
            (
                "ko",
                "시뮬레이션 포트 '%{port}'는 단일 포트가 아닌 다중 포트입니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_not_multi",
        HashMap::from([
            (
                "en",
                "Simulation port '%{port}' is a single port, not a multiport",
            ),
            ("zh", "仿真端口“%{port}”是单端口，而不是多端口"),
            (
                "de",
                "Simulationsport '%{port}' ist ein Einzelport, kein Mehrfachport",
            ),
            (
                "es",
                "El puerto de simulación «%{port}» es un puerto único, no un multipuerto",
            ),
            (
                "fr",
                "Le port de simulation « %{port} » est un port unique, pas un multiport",
            ),
            (
                "ja",
                "シミュレーションポート「%{port}」はマルチポートではなく単一ポートです",
            ),
            (
                "ko",
                "시뮬레이션 포트 '%{port}'는 다중 포트가 아닌 단일 포트입니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_invalid_handle",
        HashMap::from([
            ("en", "Invalid simulation port handle %{handle}"),
            ("zh", "无效的仿真端口句柄 %{handle}"),
            ("de", "Ungültiges Simulationsport-Handle %{handle}"),
            (
                "es",
                "Identificador de puerto de simulación no válido %{handle}",
            ),
            ("fr", "Identifiant de port de simulation invalide %{handle}"),
            ("ja", "無効なシミュレーションポートハンドル %{handle}"),
            ("ko", "잘못된 시뮬레이션 포트 핸들 %{handle}"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_invalid_subport",
        HashMap::from([
            (
                "en",
                "Invalid subport %{subport} for simulation multiport handle %{handle}",
            ),
            ("zh", "仿真多端口句柄 %{handle} 的子端口 %{subport} 无效"),
            (
                "de",
                "Ungültiger Unterport %{subport} für Simulations-Mehrfachport-Handle %{handle}",
            ),
            (
                "es",
                "Subpuerto %{subport} no válido para el identificador de multipuerto de simulación %{handle}",
            ),
            (
                "fr",
                "Sous-port %{subport} invalide pour l’identifiant de multiport de simulation %{handle}",
            ),
            (
                "ja",
                "シミュレーションマルチポートハンドル %{handle} のサブポート %{subport} は無効です",
            ),
            (
                "ko",
                "시뮬레이션 다중 포트 핸들 %{handle}의 하위 포트 %{subport}가 잘못되었습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_node_invalid_id",
        HashMap::from([
            ("en", "Invalid simulation node id %{node}"),
            ("zh", "无效的仿真节点 ID %{node}"),
            ("de", "Ungültige Simulationsknoten-ID %{node}"),
            ("es", "Id. de nodo de simulación no válido %{node}"),
            ("fr", "Identifiant de nœud de simulation invalide %{node}"),
            ("ja", "無効なシミュレーションノード ID %{node}"),
            ("ko", "잘못된 시뮬레이션 노드 ID %{node}"),
        ]),
    );
}
