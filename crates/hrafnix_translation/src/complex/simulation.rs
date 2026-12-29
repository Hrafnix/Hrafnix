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
    translation_map.set_translation_key(
        "simulation_node_unknown_component",
        HashMap::from([
            ("en", "Simulation node %{node} references port '%{port}' on a component that does not exist"),
            ("zh", "仿真节点 %{node} 引用了不存在的组件上的端口“%{port}”"),
            ("de", "Simulationsknoten %{node} verweist auf Port '%{port}' einer nicht vorhandenen Komponente"),
            ("es", "El nodo de simulación %{node} hace referencia al puerto «%{port}» de un componente que no existe"),
            ("fr", "Le nœud de simulation %{node} référence le port « %{port} » d’un composant inexistant"),
            ("ja", "シミュレーションノード %{node} が存在しないコンポーネントのポート「%{port}」を参照しています"),
            ("ko", "시뮬레이션 노드 %{node}이(가) 존재하지 않는 구성 요소의 포트 '%{port}'를 참조합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_signal_multiple_writers",
        HashMap::from([
            ("en", "Output port '%{port}' shares simulation node %{node} with another output"),
            ("zh", "输出端口“%{port}”与另一个输出共享仿真节点 %{node}"),
            ("de", "Ausgangsport '%{port}' teilt den Simulationsknoten %{node} mit einem anderen Ausgang"),
            ("es", "El puerto de salida «%{port}» comparte el nodo de simulación %{node} con otra salida"),
            ("fr", "Le port de sortie « %{port} » partage le nœud de simulation %{node} avec une autre sortie"),
            ("ja", "出力ポート「%{port}」がシミュレーションノード %{node} を別の出力と共有しています"),
            ("ko", "출력 포트 '%{port}'가 시뮬레이션 노드 %{node}을(를) 다른 출력과 공유합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_power_node_invalid_causality",
        HashMap::from([
            ("en", "Shared power node %{node} requires a C/Q pair or a single C or Q port with only passive observers (found %{c_count} C, %{q_count} Q)"),
            ("zh", "共享功率节点 %{node} 必须连接一对 C/Q 端口，或仅连接一个 C 或 Q 端口及被动观测端口（发现 %{c_count} 个 C，%{q_count} 个 Q）"),
            ("de", "Der gemeinsame Leistungsknoten %{node} benötigt ein C/Q-Paar oder einen einzelnen C- oder Q-Port mit ausschließlich passiven Beobachtern (gefunden: %{c_count} C, %{q_count} Q)"),
            ("es", "El nodo de potencia compartido %{node} requiere un par C/Q o un solo puerto C o Q con observadores exclusivamente pasivos (encontrados %{c_count} C, %{q_count} Q)"),
            ("fr", "Le nœud de puissance partagé %{node} nécessite une paire C/Q ou un seul port C ou Q avec uniquement des observateurs passifs (%{c_count} C, %{q_count} Q trouvés)"),
            ("ja", "共有パワーノード %{node} には、C/Q のペア、または受動オブザーバーのみを接続した単一の C または Q ポートが必要です（C: %{c_count}、Q: %{q_count}）"),
            ("ko", "공유 파워 노드 %{node}에는 C/Q 쌍 또는 수동 관찰자만 연결된 단일 C 또는 Q 포트가 필요합니다(C %{c_count}개, Q %{q_count}개 발견)"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_petri_net_node_invalid_causality",
        HashMap::from([
            ("en", "Petri-net node %{node} must connect exactly one C port and one Q port (found %{c_count} C, %{q_count} Q)"),
            ("zh", "Petri 网节点 %{node} 必须恰好连接一个 C 端口和一个 Q 端口（发现 %{c_count} 个 C，%{q_count} 个 Q）"),
            ("de", "Petri-Netz-Knoten %{node} muss genau einen C-Port und einen Q-Port verbinden (gefunden: %{c_count} C, %{q_count} Q)"),
            ("es", "El nodo de red de Petri %{node} debe conectar exactamente un puerto C y un puerto Q (encontrados %{c_count} C, %{q_count} Q)"),
            ("fr", "Le nœud de réseau de Petri %{node} doit relier exactement un port C et un port Q (trouvé %{c_count} C, %{q_count} Q)"),
            ("ja", "ペトリネットノード %{node} は C ポートと Q ポートをちょうど 1 つずつ接続する必要があります（C: %{c_count}、Q: %{q_count}）"),
            ("ko", "페트리 넷 노드 %{node}은(는) C 포트와 Q 포트를 정확히 하나씩 연결해야 합니다(C %{c_count}개, Q %{q_count}개 발견)"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_algebraic_loop",
        HashMap::from([
            ("en", "Component is part of an algebraic loop; insert a delay to break the loop"),
            ("zh", "组件属于代数环；请插入延迟以打破该环"),
            ("de", "Die Komponente ist Teil einer algebraischen Schleife; fügen Sie eine Verzögerung ein, um die Schleife aufzubrechen"),
            ("es", "El componente forma parte de un bucle algebraico; inserte un retardo para romper el bucle"),
            ("fr", "Le composant fait partie d’une boucle algébrique ; insérez un retard pour rompre la boucle"),
            ("ja", "コンポーネントが代数ループの一部です。ループを解消するには遅延を挿入してください"),
            ("ko", "구성 요소가 대수 루프의 일부입니다. 루프를 끊으려면 지연을 삽입하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_bidirectional_signal_unsupported",
        HashMap::from([
            ("en", "Bidirectional signal port '%{port}' is not supported by the simulation engine yet"),
            ("zh", "仿真引擎尚不支持双向信号端口“%{port}”"),
            ("de", "Der bidirektionale Signalport '%{port}' wird von der Simulations-Engine noch nicht unterstützt"),
            ("es", "El motor de simulación aún no admite el puerto de señal bidireccional «%{port}»"),
            ("fr", "Le port de signal bidirectionnel « %{port} » n’est pas encore pris en charge par le moteur de simulation"),
            ("ja", "双方向信号ポート「%{port}」はシミュレーションエンジンでまだサポートされていません"),
            ("ko", "양방향 신호 포트 '%{port}'은(는) 아직 시뮬레이션 엔진에서 지원되지 않습니다"),
        ]),
    );
}
