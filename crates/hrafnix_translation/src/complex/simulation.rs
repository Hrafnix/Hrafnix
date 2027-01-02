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
            ("zh", "端口“%{port}”的类型未知，无法模拟"),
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
            ("zh", "模拟节点域不匹配：应为“%{expected}”，实际为“%{actual}”"),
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
            ("zh", "未知的模拟端口“%{port}”"),
            ("de", "Unbekannter Simulationsport '%{port}'"),
            ("es", "Puerto de simulación desconocido «%{port}»"),
            ("fr", "Port de simulation inconnu « %{port} »"),
            ("ja", "不明なシミュレーションポート「%{port}」"),
            ("ko", "알 수 없는 시뮬레이션 포트 '%{port}'"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_read_only",
        HashMap::from([
            (
                "en",
                "Simulation port '%{port}' is read-only in this TLM phase",
            ),
            ("zh", "模拟端口“%{port}”在当前 TLM 阶段为只读"),
            (
                "de",
                "Simulationsport '%{port}' ist in dieser TLM-Phase schreibgeschützt",
            ),
            (
                "es",
                "El puerto de simulación «%{port}» es de solo lectura en esta fase de TLM",
            ),
            (
                "fr",
                "Le port de simulation « %{port} » est en lecture seule pendant cette phase TLM",
            ),
            (
                "ja",
                "シミュレーションポート「%{port}」はこの TLM フェーズでは読み取り専用です",
            ),
            (
                "ko",
                "시뮬레이션 포트 '%{port}'는 이 TLM 단계에서 읽기 전용입니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_port_not_single",
        HashMap::from([
            (
                "en",
                "Simulation port '%{port}' is a multiport, not a single port",
            ),
            ("zh", "模拟端口“%{port}”是多端口，而不是单端口"),
            (
                "de",
                "Simulationsport '%{port}' ist ein Mehrfachport, kein Einzelport",
            ),
            (
                "es",
                "El puerto de simulación «%{port}» es un puerto múltiple, no un puerto único",
            ),
            (
                "fr",
                "Le port de simulation « %{port} » est un port multiple, pas un port simple",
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
            ("zh", "模拟端口“%{port}”是单端口，而不是多端口"),
            (
                "de",
                "Simulationsport '%{port}' ist ein Einzelport, kein Mehrfachport",
            ),
            (
                "es",
                "El puerto de simulación «%{port}» es un puerto único, no un puerto múltiple",
            ),
            (
                "fr",
                "Le port de simulation « %{port} » est un port simple, pas un port multiple",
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
            ("zh", "无效的模拟端口句柄 %{handle}"),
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
            ("zh", "模拟多端口句柄 %{handle} 的子端口 %{subport} 无效"),
            (
                "de",
                "Ungültiger Unterport %{subport} für Simulations-Mehrfachport-Handle %{handle}",
            ),
            (
                "es",
                "Subpuerto %{subport} no válido para el identificador de puerto múltiple de simulación %{handle}",
            ),
            (
                "fr",
                "Sous-port %{subport} invalide pour l’identifiant de port multiple de simulation %{handle}",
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
            ("en", "Invalid simulation node ID %{node}"),
            ("zh", "无效的模拟节点 ID %{node}"),
            ("de", "Ungültige Simulationsknoten-ID %{node}"),
            ("es", "Id. de nodo de simulación no válido %{node}"),
            ("fr", "Identifiant de nœud de simulation invalide %{node}"),
            ("ja", "無効なシミュレーションノード ID %{node}"),
            ("ko", "잘못된 시뮬레이션 노드 ID %{node}"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_config_missing_setting",
        HashMap::from([
            ("en", "Model global settings are missing required simulation timing setting '%{setting}'"),
            ("zh", "模型全局设置缺少必需的模拟时间设置“%{setting}”"),
            ("de", "In den globalen Modelleinstellungen fehlt die erforderliche Simulationszeiteinstellung '%{setting}'"),
            ("es", "A la configuración global del modelo le falta el ajuste obligatorio de tiempo de simulación «%{setting}»"),
            ("fr", "Les paramètres globaux du modèle ne contiennent pas le paramètre de temps de simulation requis « %{setting} »"),
            ("ja", "モデルのグローバル設定に必要なシミュレーション時間設定「%{setting}」がありません"),
            ("ko", "모델 전역 설정에 필수 시뮬레이션 시간 설정 '%{setting}'이(가) 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_config_invalid_setting",
        HashMap::from([
            ("en", "Model global setting '%{setting}' is not a valid simulation time value"),
            ("zh", "模型全局设置“%{setting}”不是有效的模拟时间值"),
            ("de", "Die globale Modelleinstellung '%{setting}' ist kein gültiger Simulationszeitwert"),
            ("es", "La configuración global del modelo «%{setting}» no es un valor de tiempo de simulación válido"),
            ("fr", "Le paramètre global du modèle « %{setting} » n’est pas une valeur de temps de simulation valide"),
            ("ja", "モデルのグローバル設定「%{setting}」は有効なシミュレーション時間値ではありません"),
            ("ko", "모델 전역 설정 '%{setting}'은(는) 유효한 시뮬레이션 시간 값이 아닙니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_config_invalid_start_time",
        HashMap::from([
            (
                "en",
                "Simulation start time %{start_time} must be greater than or equal to zero",
            ),
            ("zh", "模拟开始时间 %{start_time} 必须大于或等于零"),
            (
                "de",
                "Die Simulationsstartzeit %{start_time} muss größer oder gleich null sein",
            ),
            (
                "es",
                "El tiempo de inicio de simulación %{start_time} debe ser mayor o igual que cero",
            ),
            (
                "fr",
                "Le temps de début de simulation %{start_time} doit être supérieur ou égal à zéro",
            ),
            (
                "ja",
                "シミュレーション開始時刻 %{start_time} は 0 以上でなければなりません",
            ),
            (
                "ko",
                "시뮬레이션 시작 시간 %{start_time}은(는) 0 이상이어야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_config_non_finite",
        HashMap::from([
            ("en", "Simulation start time, stop time, and time step must be finite numbers"),
            ("zh", "模拟开始时间、停止时间和时间步长必须为有限数值"),
            ("de", "Startzeit, Endzeit und Zeitschritt der Simulation müssen endliche Zahlen sein"),
            ("es", "El tiempo de inicio, el tiempo de finalización y el paso de tiempo de la simulación deben ser números finitos"),
            ("fr", "Le temps de début, le temps de fin et le pas de temps de la simulation doivent être des nombres finis"),
            ("ja", "シミュレーションの開始時刻、終了時刻、時間刻みは有限の数値である必要があります"),
            ("ko", "시뮬레이션 시작 시간, 종료 시간 및 시간 간격은 유한한 숫자여야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_config_invalid_time_step",
        HashMap::from([
            (
                "en",
                "Simulation time step %{time_step} must be greater than zero",
            ),
            ("zh", "模拟时间步长 %{time_step} 必须大于零"),
            (
                "de",
                "Der Simulationszeitschritt %{time_step} muss größer als null sein",
            ),
            (
                "es",
                "El paso de tiempo de simulación %{time_step} debe ser mayor que cero",
            ),
            (
                "fr",
                "Le pas de temps de simulation %{time_step} doit être supérieur à zéro",
            ),
            (
                "ja",
                "シミュレーション時間刻み %{time_step} は 0 より大きくなければなりません",
            ),
            (
                "ko",
                "시뮬레이션 시간 간격 %{time_step}은(는) 0보다 커야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_config_too_many_steps",
        HashMap::from([
            ("en", "Simulation requires too many time steps (%{steps}); the maximum is %{max_steps}"),
            ("zh", "模拟所需的时间步数过多（%{steps}）；最大值为 %{max_steps}"),
            ("de", "Die Simulation erfordert zu viele Zeitschritte (%{steps}); das Maximum ist %{max_steps}"),
            ("es", "La simulación requiere demasiados pasos de tiempo (%{steps}); el máximo es %{max_steps}"),
            ("fr", "La simulation nécessite trop de pas de temps (%{steps}) ; le maximum est %{max_steps}"),
            ("ja", "シミュレーションに必要な時間ステップ数（%{steps}）が多すぎます。最大値は %{max_steps} です"),
            ("ko", "시뮬레이션에 필요한 시간 간격 수(%{steps})가 너무 많습니다. 최대값은 %{max_steps}입니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_config_unrepresentable_timestamps",
        HashMap::from([
            ("en", "The fixed time step cannot produce finite simulation times with at least 16 bits of sub-step precision over the requested range (increase the time step or reduce the stop time)"),
            ("zh", "在请求的时间范围内，固定时间步长无法生成有限且具有至少 16 位子步精度的模拟时间（请增大时间步长或减小停止时间）"),
            ("de", "Mit dem festen Zeitschritt lassen sich im angeforderten Zeitbereich keine endlichen Simulationszeiten mit mindestens 16 Bit Unterschritt-Genauigkeit erzeugen (Zeitschritt vergrößern oder Stoppzeit verringern)"),
            ("es", "El paso de tiempo fijo no puede generar tiempos de simulación finitos con al menos 16 bits de precisión de subpaso en el intervalo solicitado (aumente el paso de tiempo o reduzca el tiempo final)"),
            ("fr", "Le pas de temps fixe ne permet pas d’obtenir des temps de simulation finis avec au moins 16 bits de précision par pas sur l’intervalle demandé (augmentez le pas de temps ou réduisez le temps de fin)"),
            ("ja", "指定された範囲では、固定時間ステップで有限かつ少なくとも16ビットのサブステップ精度を持つシミュレーション時刻を生成できません（時間ステップを大きくするか、終了時刻を小さくしてください）"),
            ("ko", "요청된 범위에서는 고정 시간 간격으로 유한하며 최소 16비트의 하위 스텝 정밀도를 가진 시뮬레이션 시간을 생성할 수 없습니다(시간 간격을 늘리거나 종료 시간을 줄이세요)"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_interrupted",
        HashMap::from([
            ("en", "Simulation interrupted"),
            ("zh", "模拟已中断"),
            ("de", "Simulation unterbrochen"),
            ("es", "Simulación interrumpida"),
            ("fr", "Simulation interrompue"),
            ("ja", "シミュレーションが中断されました"),
            ("ko", "시뮬레이션이 중단되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_worker_spawn_failed",
        HashMap::from([
            ("en", "Could not start a simulation worker thread"),
            ("zh", "无法启动模拟工作线程"),
            (
                "de",
                "Ein Arbeitsthread für die Simulation konnte nicht gestartet werden",
            ),
            (
                "es",
                "No se pudo iniciar un hilo de trabajo de la simulación",
            ),
            ("fr", "Impossible de démarrer un thread de simulation"),
            (
                "ja",
                "シミュレーションのワーカースレッドを起動できませんでした",
            ),
            ("ko", "시뮬레이션 작업 스레드를 시작할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_node_unknown_component",
        HashMap::from([
            ("en", "Simulation node %{node} references port '%{port}' on a component that does not exist"),
            ("zh", "模拟节点 %{node} 引用了不存在的组件上的端口“%{port}”"),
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
            ("zh", "输出端口“%{port}”与另一个输出共享模拟节点 %{node}"),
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
            ("ko", "공유 동력 노드 %{node}에는 C/Q 쌍 또는 수동 관측 포트만 연결된 단일 C 또는 Q 포트가 필요합니다(C %{c_count}개, Q %{q_count}개 발견)"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_petri_net_node_invalid_causality",
        HashMap::from([
            ("en", "Petri-net node %{node} must connect exactly one C port and one Q port (found %{c_count} C, %{q_count} Q)"),
            ("zh", "Petri 网节点 %{node} 必须恰好连接一个 C 端口和一个 Q 端口（发现 %{c_count} 个 C，%{q_count} 个 Q）"),
            ("de", "Petri-Netz-Knoten %{node} muss genau einen C-Port und einen Q-Port verbinden (gefunden: %{c_count} C, %{q_count} Q)"),
            ("es", "El nodo de red de Petri %{node} debe conectar exactamente un puerto C y un puerto Q (encontrados %{c_count} C, %{q_count} Q)"),
            ("fr", "Le nœud de réseau de Petri %{node} doit relier exactement un port C et un port Q (%{c_count} C, %{q_count} Q trouvés)"),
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
            ("zh", "模拟引擎尚不支持双向信号端口“%{port}”"),
            ("de", "Der bidirektionale Signalport '%{port}' wird von der Simulations-Engine noch nicht unterstützt"),
            ("es", "El motor de simulación aún no admite el puerto de señal bidireccional «%{port}»"),
            ("fr", "Le port de signal bidirectionnel « %{port} » n’est pas encore pris en charge par le moteur de simulation"),
            ("ja", "双方向信号ポート「%{port}」はシミュレーションエンジンでまだサポートされていません"),
            ("ko", "양방향 신호 포트 '%{port}'은(는) 아직 시뮬레이션 엔진에서 지원되지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_archive_write",
        HashMap::from([
            ("en", "Failed to write simulation result archive '%{path}': %{error}"),
            ("zh", "无法写入模拟结果归档“%{path}”：%{error}"),
            ("de", "Das Simulationsergebnis-Archiv '%{path}' konnte nicht geschrieben werden: %{error}"),
            ("es", "No se pudo escribir el archivo de resultados de simulación «%{path}»: %{error}"),
            ("fr", "Impossible d’écrire l’archive de résultats de simulation « %{path} » : %{error}"),
            ("ja", "シミュレーション結果アーカイブ「%{path}」を書き込めませんでした: %{error}"),
            ("ko", "시뮬레이션 결과 아카이브 '%{path}'를 쓸 수 없습니다: %{error}"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_array_create",
        HashMap::from([
            (
                "en",
                "Failed to create simulation result array '%{path}': %{error}",
            ),
            ("zh", "无法创建模拟结果数组“%{path}”：%{error}"),
            (
                "de",
                "Das Simulationsergebnis-Array '%{path}' konnte nicht erstellt werden: %{error}",
            ),
            (
                "es",
                "No se pudo crear la matriz de resultados de simulación «%{path}»: %{error}",
            ),
            (
                "fr",
                "Impossible de créer le tableau de résultats de simulation « %{path} » : %{error}",
            ),
            (
                "ja",
                "シミュレーション結果配列「%{path}」を作成できませんでした: %{error}",
            ),
            (
                "ko",
                "시뮬레이션 결과 배열 '%{path}'를 만들 수 없습니다: %{error}",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_chunk_write",
        HashMap::from([
            ("en", "Failed to write simulation result data for '%{path}': %{error}"),
            ("zh", "无法写入“%{path}”的模拟结果数据：%{error}"),
            ("de", "Simulationsergebnisdaten für '%{path}' konnten nicht geschrieben werden: %{error}"),
            ("es", "No se pudieron escribir los datos de resultados de simulación de «%{path}»: %{error}"),
            ("fr", "Impossible d’écrire les données de résultats de simulation pour « %{path} » : %{error}"),
            ("ja", "「%{path}」のシミュレーション結果データを書き込めませんでした: %{error}"),
            ("ko", "'%{path}'의 시뮬레이션 결과 데이터를 쓸 수 없습니다: %{error}"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_group_create",
        HashMap::from([
            (
                "en",
                "Failed to create simulation result group '%{path}': %{error}",
            ),
            ("zh", "无法创建模拟结果组“%{path}”：%{error}"),
            (
                "de",
                "Die Simulationsergebnis-Gruppe '%{path}' konnte nicht erstellt werden: %{error}",
            ),
            (
                "es",
                "No se pudo crear el grupo de resultados de simulación «%{path}»: %{error}",
            ),
            (
                "fr",
                "Impossible de créer le groupe de résultats de simulation « %{path} » : %{error}",
            ),
            (
                "ja",
                "シミュレーション結果グループ「%{path}」を作成できませんでした: %{error}",
            ),
            (
                "ko",
                "시뮬레이션 결과 그룹 '%{path}'를 만들 수 없습니다: %{error}",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_metadata_write",
        HashMap::from([
            ("en", "Failed to write simulation result metadata for '%{path}': %{error}"),
            ("zh", "无法写入“%{path}”的模拟结果元数据：%{error}"),
            ("de", "Simulationsergebnis-Metadaten für '%{path}' konnten nicht geschrieben werden: %{error}"),
            ("es", "No se pudieron escribir los metadatos de resultados de simulación de «%{path}»: %{error}"),
            ("fr", "Impossible d’écrire les métadonnées de résultats de simulation pour « %{path} » : %{error}"),
            ("ja", "「%{path}」のシミュレーション結果メタデータを書き込めませんでした: %{error}"),
            ("ko", "'%{path}'의 시뮬레이션 결과 메타데이터를 쓸 수 없습니다: %{error}"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_resize",
        HashMap::from([
            ("en", "Failed to resize simulation result array '%{path}': %{error}"),
            ("zh", "无法调整模拟结果数组“%{path}”的大小：%{error}"),
            ("de", "Die Größe des Simulationsergebnis-Arrays '%{path}' konnte nicht geändert werden: %{error}"),
            ("es", "No se pudo cambiar el tamaño de la matriz de resultados de simulación «%{path}»: %{error}"),
            ("fr", "Impossible de redimensionner le tableau de résultats de simulation « %{path} » : %{error}"),
            ("ja", "シミュレーション結果配列「%{path}」のサイズを変更できませんでした: %{error}"),
            ("ko", "시뮬레이션 결과 배열 '%{path}'의 크기를 변경할 수 없습니다: %{error}"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_signal_width_changed",
        HashMap::from([
            ("en", "Signal width of simulation result port '%{path}' changed from %{expected} to %{actual} values; N-dimensional signal widths must stay fixed after initialization"),
            ("zh", "模拟结果端口“%{path}”的信号宽度从 %{expected} 个值变为 %{actual} 个值；N 维信号宽度在初始化后必须保持不变"),
            ("de", "Die Signalbreite des Simulationsergebnis-Ports '%{path}' hat sich von %{expected} auf %{actual} Werte geändert; N-dimensionale Signalbreiten müssen nach der Initialisierung unverändert bleiben"),
            ("es", "El ancho de señal del puerto de resultados de simulación «%{path}» cambió de %{expected} a %{actual} valores; el ancho de las señales N-dimensionales debe permanecer fijo tras la inicialización"),
            ("fr", "La largeur du signal du port de résultats de simulation « %{path} » est passée de %{expected} à %{actual} valeurs ; la largeur des signaux N-dimensionnels doit rester fixe après l’initialisation"),
            ("ja", "シミュレーション結果ポート「%{path}」の信号幅が %{expected} 個から %{actual} 個に変わりました。N 次元信号の幅は初期化後に変更できません"),
            ("ko", "시뮬레이션 결과 포트 '%{path}'의 신호 폭이 %{expected}개에서 %{actual}개로 변경되었습니다. N차원 신호 폭은 초기화 후 고정되어야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_store_not_empty",
        HashMap::from([
            ("en", "Simulation result store '%{path}' already contains data; choose an empty location"),
            ("zh", "模拟结果存储“%{path}”已包含数据；请选择一个空位置"),
            ("de", "Der Simulationsergebnis-Speicher '%{path}' enthält bereits Daten; wählen Sie einen leeren Speicherort"),
            ("es", "El almacén de resultados de simulación «%{path}» ya contiene datos; elija una ubicación vacía"),
            ("fr", "Le stockage de résultats de simulation « %{path} » contient déjà des données ; choisissez un emplacement vide"),
            ("ja", "シミュレーション結果ストア「%{path}」には既にデータがあります。空の場所を選択してください"),
            ("ko", "시뮬레이션 결과 저장소 '%{path}'에 이미 데이터가 있습니다. 빈 위치를 선택하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_store_open",
        HashMap::from([
            (
                "en",
                "Failed to open simulation result store '%{path}': %{error}",
            ),
            ("zh", "无法打开模拟结果存储“%{path}”：%{error}"),
            (
                "de",
                "Der Simulationsergebnis-Speicher '%{path}' konnte nicht geöffnet werden: %{error}",
            ),
            (
                "es",
                "No se pudo abrir el almacén de resultados de simulación «%{path}»: %{error}",
            ),
            (
                "fr",
                "Impossible d’ouvrir le stockage de résultats de simulation « %{path} » : %{error}",
            ),
            (
                "ja",
                "シミュレーション結果ストア「%{path}」を開けませんでした: %{error}",
            ),
            (
                "ko",
                "시뮬레이션 결과 저장소 '%{path}'를 열 수 없습니다: %{error}",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_metrics_empty_series",
        HashMap::from([
            ("en", "Time series is empty"),
            ("zh", "时间序列为空"),
            ("de", "Zeitreihe ist leer"),
            ("es", "La serie temporal está vacía"),
            ("fr", "La série temporelle est vide"),
            ("ja", "時系列が空です"),
            ("ko", "시계열이 비어 있습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_metrics_length_mismatch",
        HashMap::from([
            (
                "en",
                "Time series sample count mismatch (baseline: %{baseline_len}, actual: %{actual_len})",
            ),
            (
                "zh",
                "时间序列采样数量不匹配（基线：%{baseline_len}，实际：%{actual_len}）",
            ),
            (
                "de",
                "Abweichung der Abtastanzahl der Zeitreihe (Basis: %{baseline_len}, tatsächlich: %{actual_len})",
            ),
            (
                "es",
                "Desajuste en el número de muestras de la serie temporal (referencia: %{baseline_len}, real: %{actual_len})",
            ),
            (
                "fr",
                "Nombre d’échantillons de la série temporelle différent (référence : %{baseline_len}, réel : %{actual_len})",
            ),
            (
                "ja",
                "時系列のサンプル数が一致しません（ベースライン: %{baseline_len}、実測: %{actual_len}）",
            ),
            (
                "ko",
                "시계열 샘플 수가 일치하지 않습니다(기준선: %{baseline_len}, 실제: %{actual_len})",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_metrics_non_finite",
        HashMap::from([
            ("en", "Time series contains NaN or infinite values"),
            ("zh", "时间序列包含 NaN 或无穷大值"),
            ("de", "Zeitreihe enthält NaN- oder unendliche Werte"),
            ("es", "La serie temporal contiene valores NaN o infinitos"),
            (
                "fr",
                "La série temporelle contient des valeurs NaN ou infinies",
            ),
            ("ja", "時系列に NaN または無限大の値が含まれています"),
            ("ko", "시계열에 NaN 또는 무한대 값이 포함되어 있습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_metrics_time_grid_mismatch",
        HashMap::from([
            (
                "en",
                "Time grid mismatch at sample %{index} (baseline: %{baseline} s, actual: %{actual} s)",
            ),
            (
                "zh",
                "第 %{index} 个采样点的时间网格不匹配（基线：%{baseline} s，实际：%{actual} s）",
            ),
            (
                "de",
                "Zeitgitter-Abweichung bei Abtastpunkt %{index} (Basis: %{baseline} s, tatsächlich: %{actual} s)",
            ),
            (
                "es",
                "Desajuste en la malla temporal en la muestra %{index} (referencia: %{baseline} s, real: %{actual} s)",
            ),
            (
                "fr",
                "Décalage de la grille temporelle à l’échantillon %{index} (référence : %{baseline} s, réel : %{actual} s)",
            ),
            (
                "ja",
                "サンプル %{index} で時間グリッドが一致しません（ベースライン: %{baseline} s、実測: %{actual} s）",
            ),
            (
                "ko",
                "샘플 %{index}에서 시간 그리드가 일치하지 않습니다(기준선: %{baseline} s, 실제: %{actual} s)",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_array_not_found",
        HashMap::from([
            ("en", "Simulation result array '%{path}' was not found"),
            ("zh", "未找到模拟结果数组“%{path}”"),
            (
                "de",
                "Simulationsergebnis-Array '%{path}' wurde nicht gefunden",
            ),
            (
                "es",
                "No se encontró la matriz de resultados de simulación «%{path}»",
            ),
            (
                "fr",
                "Le tableau de résultats de simulation « %{path} » est introuvable",
            ),
            ("ja", "シミュレーション結果配列「%{path}」が見つかりません"),
            (
                "ko",
                "시뮬레이션 결과 배열 '%{path}'을(를) 찾을 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_array_read",
        HashMap::from([
            (
                "en",
                "Failed to read simulation result array '%{path}': %{error}",
            ),
            ("zh", "无法读取模拟结果数组“%{path}”：%{error}"),
            (
                "de",
                "Simulationsergebnis-Array '%{path}' konnte nicht gelesen werden: %{error}",
            ),
            (
                "es",
                "No se pudo leer la matriz de resultados de simulación «%{path}»: %{error}",
            ),
            (
                "fr",
                "Impossible de lire le tableau de résultats de simulation « %{path} » : %{error}",
            ),
            (
                "ja",
                "シミュレーション結果配列「%{path}」を読み込めませんでした: %{error}",
            ),
            (
                "ko",
                "시뮬레이션 결과 배열 '%{path}'을(를) 읽지 못했습니다: %{error}",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_zarr_array_unexpected_shape",
        HashMap::from([
            (
                "en",
                "Expected 1D simulation result array at '%{path}', got shape %{shape}",
            ),
            (
                "zh",
                "预期在“%{path}”处为一维模拟结果数组，但实际形状为 %{shape}",
            ),
            (
                "de",
                "1D-Simulationsergebnis-Array unter '%{path}' erwartet, Form %{shape} erhalten",
            ),
            (
                "es",
                "Se esperaba una matriz de resultados de simulación 1D en «%{path}», se obtuvo la forma %{shape}",
            ),
            (
                "fr",
                "Un tableau de résultats de simulation 1D était attendu à « %{path} », forme obtenue : %{shape}",
            ),
            (
                "ja",
                "「%{path}」には 1 次元のシミュレーション結果配列が必要ですが、形状 %{shape} が見つかりました",
            ),
            (
                "ko",
                "'%{path}'에 1차원 시뮬레이션 결과 배열이 필요하지만 %{shape} 형태를 받았습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_divide_by_zero",
        HashMap::from([
            ("en", "Division by zero in signal divide component"),
            ("zh", "信号除法组件中出现除以零错误"),
            ("de", "Division durch null in der Signaldivisionskomponente"),
            (
                "es",
                "División por cero en el componente de división de señal",
            ),
            (
                "fr",
                "Division par zéro dans le composant de division de signal",
            ),
            ("ja", "信号除算コンポーネントでゼロ除算が発生しました"),
            (
                "ko",
                "신호 나눗셈 구성 요소에서 0으로 나누기가 발생했습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_delay_buffer_allocation_failed",
        HashMap::from([
            (
                "en",
                "Delay buffer allocation failed: required history exceeds supported memory capacity",
            ),
            ("zh", "延迟缓冲区分配失败：所需历史记录超出支持的内存容量"),
            (
                "de",
                "Zuweisung des Verzögerungspuffers fehlgeschlagen: Der erforderliche Verlauf überschreitet die unterstützte Speicherkapazität",
            ),
            (
                "es",
                "Error al asignar el búfer de retardo: el historial requerido supera la capacidad de memoria admitida",
            ),
            (
                "fr",
                "Échec de l’allocation du tampon de retard : l’historique requis dépasse la capacité mémoire prise en charge",
            ),
            (
                "ja",
                "遅延バッファの確保に失敗しました：必要な履歴がサポートされるメモリ容量を超えています",
            ),
            (
                "ko",
                "지연 버퍼 할당에 실패했습니다: 필요한 이력이 지원되는 메모리 용량을 초과합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "simulation_non_finite",
        HashMap::from([
            ("en", "Simulation value '%{name}' is not finite (%{value})"),
            ("zh", "模拟值“%{name}”不是有限值（%{value}）"),
            (
                "de",
                "Simulationswert '%{name}' ist nicht endlich (%{value})",
            ),
            (
                "es",
                "El valor de simulación «%{name}» no es finito (%{value})",
            ),
            (
                "fr",
                "La valeur de simulation « %{name} » n’est pas finie (%{value})",
            ),
            (
                "ja",
                "シミュレーション値「%{name}」は有限ではありません（%{value}）",
            ),
            (
                "ko",
                "시뮬레이션 값 '%{name}'이(가) 유한하지 않습니다(%{value})",
            ),
        ]),
    );
}
