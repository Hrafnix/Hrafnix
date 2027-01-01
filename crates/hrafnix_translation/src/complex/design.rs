use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds localized design messages for models, components, and projects.
pub(crate) fn add_design_translation_map(translation_map: &mut SharedStringTranslationMap) {
    add_model_translation_map(translation_map);
    add_component_translation_map(translation_map);
    add_project_translation_map(translation_map);
    translation_map.set_translation_key(
        "design_edit_conflict",
        HashMap::from([
            ("en", "'%{path}' changed during the edit"),
            ("zh", "“%{path}”在编辑期间发生了更改"),
            ("de", "'%{path}' wurde während der Bearbeitung geändert"),
            ("es", "'%{path}' cambió durante la edición"),
            ("fr", "« %{path} » a été modifié pendant l’édition"),
            ("ja", "編集中に '%{path}' が変更されました"),
            ("ko", "편집 중에 '%{path}'이(가) 변경되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_instance_source_cycle",
        HashMap::from([
            (
                "en",
                "Component reference to '%{source}' creates a dependency cycle",
            ),
            ("zh", "对组件“%{source}”的引用形成了循环依赖"),
            (
                "de",
                "Der Verweis auf die Komponente '%{source}' erzeugt eine zyklische Abhängigkeit",
            ),
            (
                "es",
                "La referencia al componente «%{source}» crea una dependencia cíclica",
            ),
            (
                "fr",
                "La référence au composant « %{source} » crée une dépendance cyclique",
            ),
            (
                "ja",
                "コンポーネント「%{source}」への参照が循環依存を作ります",
            ),
            (
                "ko",
                "구성 요소 '%{source}'에 대한 참조가 순환 종속성을 만듭니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_node_multiport_connection",
        HashMap::from([
            ("en", "Cannot connect multiport %{source_component}/%{source_port} directly to multiport %{destination_component}/%{destination_port}"),
            ("zh", "不能将多端口 %{source_component}/%{source_port} 直接连接到多端口 %{destination_component}/%{destination_port}"),
            ("de", "Der Mehrfachport %{source_component}/%{source_port} kann nicht direkt mit dem Mehrfachport %{destination_component}/%{destination_port} verbunden werden"),
            ("es", "No se puede conectar directamente el puerto múltiple %{source_component}/%{source_port} al puerto múltiple %{destination_component}/%{destination_port}"),
            ("fr", "Impossible de relier directement le port multiple %{source_component}/%{source_port} au port multiple %{destination_component}/%{destination_port}"),
            ("ja", "マルチポート %{source_component}/%{source_port} をマルチポート %{destination_component}/%{destination_port} に直接接続することはできません"),
            ("ko", "다중 포트 %{source_component}/%{source_port}을(를) 다중 포트 %{destination_component}/%{destination_port}에 직접 연결할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_node_multiple_writers",
        HashMap::from([
            (
                "en",
                "A simulation node cannot have more than one signal output",
            ),
            ("zh", "一个模拟节点不能有多个信号输出端口"),
            (
                "de",
                "Ein Simulationsknoten darf höchstens einen Signalausgang haben",
            ),
            (
                "es",
                "Un nodo de simulación no puede tener más de una salida de señal",
            ),
            (
                "fr",
                "Un nœud de simulation ne peut pas avoir plus d’une sortie de signal",
            ),
            (
                "ja",
                "シミュレーションノードに複数の信号出力を接続することはできません",
            ),
            (
                "ko",
                "시뮬레이션 노드에는 신호 출력을 하나만 연결할 수 있습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_node_too_many_petri_net_ports",
        HashMap::from([
            (
                "en",
                "A simulation node cannot have more than two Petri-net port attachments",
            ),
            ("zh", "一个模拟节点最多只能连接两个 Petri 网端口"),
            (
                "de",
                "Ein Simulationsknoten darf höchstens zwei Petri-Netz-Anschlüsse haben",
            ),
            (
                "es",
                "Un nodo de simulación no puede tener más de dos conexiones de puertos de red de Petri",
            ),
            (
                "fr",
                "Un nœud de simulation ne peut pas avoir plus de deux raccordements de ports de réseau de Petri",
            ),
            (
                "ja",
                "シミュレーションノードにはペトリネットポートを二つまでしか接続できません",
            ),
            (
                "ko",
                "시뮬레이션 노드에는 페트리 넷 포트 연결을 두 개까지만 허용합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_node_too_many_power_ports",
        HashMap::from([
            ("en", "A simulation node cannot have more than two power port attachments"),
            ("zh", "一个模拟节点最多只能连接两个功率端口"),
            ("de", "Ein Simulationsknoten darf höchstens zwei Leistungsanschlüsse haben"),
            ("es", "Un nodo de simulación no puede tener más de dos conexiones de puertos de potencia"),
            ("fr", "Un nœud de simulation ne peut pas avoir plus de deux raccordements de ports de puissance"),
            ("ja", "シミュレーションノードにはパワーポートを 2 つまでしか接続できません"),
            ("ko", "시뮬레이션 노드에는 동력 포트 연결을 두 개까지만 허용합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_node_undriven_required_input",
        HashMap::from([
            ("en", "Required input %{component}/%{port} is not driven by a signal output from another component"),
            ("zh", "必需输入 %{component}/%{port} 未由其他组件的信号输出驱动"),
            ("de", "Der erforderliche Eingang %{component}/%{port} wird von keinem Signalausgang einer anderen Komponente gespeist"),
            ("es", "Ninguna salida de señal de otro componente alimenta la entrada obligatoria %{component}/%{port}"),
            ("fr", "Aucune sortie de signal d’un autre composant n’alimente l’entrée obligatoire %{component}/%{port}"),
            ("ja", "必須入力 %{component}/%{port} は別のコンポーネントの信号出力で駆動されていません"),
            ("ko", "필수 입력 %{component}/%{port}이(가) 다른 구성 요소의 신호 출력에 의해 구동되지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_node_missing_required_peer",
        HashMap::from([
            ("en", "Required port %{component}/%{port} has no compatible connection to another component"),
            ("zh", "必需端口 %{component}/%{port} 未连接到其他组件的兼容端口"),
            ("de", "Der erforderliche Port %{component}/%{port} ist mit keinem kompatiblen Port einer anderen Komponente verbunden"),
            ("es", "El puerto obligatorio %{component}/%{port} no está conectado a un puerto compatible de otro componente"),
            ("fr", "Le port obligatoire %{component}/%{port} n’est relié à aucun port compatible d’un autre composant"),
            ("ja", "必須ポート %{component}/%{port} は別のコンポーネントの互換ポートに接続されていません"),
            ("ko", "필수 포트 %{component}/%{port}이(가) 다른 구성 요소의 호환 포트에 연결되어 있지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_tree_too_large",
        HashMap::from([
            ("en", "The model expands to more than %{limit} components"),
            ("zh", "模型展开后超过 %{limit} 个组件"),
            (
                "de",
                "Das Modell expandiert auf mehr als %{limit} Komponenten",
            ),
            ("es", "El modelo se expande a más de %{limit} componentes"),
            (
                "fr",
                "Le modèle se développe en plus de %{limit} composants",
            ),
            (
                "ja",
                "モデルを展開すると %{limit} 個を超えるコンポーネントになります",
            ),
            ("ko", "모델을 펼치면 구성 요소가 %{limit}개를 초과합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_instance_source_stale",
        HashMap::from([
            (
                "en",
                "The stored interface differs from definition '%{source}'",
            ),
            ("zh", "保存的接口与定义“%{source}”不同"),
            (
                "de",
                "Die gespeicherte Schnittstelle weicht von der Definition '%{source}' ab",
            ),
            (
                "es",
                "La interfaz guardada difiere de la definición «%{source}»",
            ),
            (
                "fr",
                "L’interface enregistrée diffère de la définition « %{source} »",
            ),
            (
                "ja",
                "保存済みのインターフェースが定義「%{source}」と異なります",
            ),
            ("ko", "저장된 인터페이스가 정의 '%{source}'와 다릅니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_instance_builtin_source_missing",
        HashMap::from([
            ("en", "Built-in definition '%{source}' is not registered"),
            ("zh", "内置定义“%{source}”未注册"),
            (
                "de",
                "Die integrierte Definition '%{source}' ist nicht registriert",
            ),
            (
                "es",
                "La definición integrada «%{source}» no está registrada",
            ),
            (
                "fr",
                "La définition intégrée « %{source} » n’est pas enregistrée",
            ),
            ("ja", "組み込み定義「%{source}」は登録されていません"),
            ("ko", "내장 정의 '%{source}'가 등록되지 않았습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_instance_external_source_unresolved",
        HashMap::from([
            ("en", "External definition '%{source}' was not resolved"),
            ("zh", "未解析外部定义“%{source}”"),
            (
                "de",
                "Die externe Definition '%{source}' wurde nicht aufgelöst",
            ),
            ("es", "No se resolvió la definición externa «%{source}»"),
            (
                "fr",
                "La définition externe « %{source} » n’a pas été résolue",
            ),
            ("ja", "外部定義「%{source}」は解決されていません"),
            ("ko", "외부 정의 '%{source}'가 확인되지 않았습니다"),
        ]),
    );
}

/// Adds model editing diagnostics.
fn add_model_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "design_model_no_saved_snapshot",
        HashMap::from([
            ("en", "This model has no saved state to revert to"),
            ("zh", "此模型没有可还原的已保存状态"),
            (
                "de",
                "Für dieses Modell gibt es keinen gespeicherten Stand zur Wiederherstellung",
            ),
            (
                "es",
                "Este modelo no tiene un estado guardado al que volver",
            ),
            ("fr", "Ce modèle n’a aucun état enregistré à restaurer"),
            ("ja", "このモデルには復元できる保存済みの状態がありません"),
            ("ko", "이 모델에는 되돌릴 수 있는 저장된 상태가 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_connection_not_found",
        HashMap::from([
            (
                "en",
                "Connection '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' was not found in the model",
            ),
            (
                "zh",
                "模型中未找到连接“%{source_component}.%{source_port}” -> “%{destination_component}.%{destination_port}”",
            ),
            (
                "de",
                "Verbindung '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' wurde im Modell nicht gefunden",
            ),
            (
                "es",
                "No se encontró la conexión '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' en el modelo",
            ),
            (
                "fr",
                "La connexion '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' est introuvable dans le modèle",
            ),
            (
                "ja",
                "モデル内に接続 '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' が見つかりません",
            ),
            (
                "ko",
                "모델에서 연결 '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}'을(를) 찾을 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_component_not_found",
        HashMap::from([
            ("en", "Component '%{id}' was not found in the model"),
            ("zh", "模型中未找到组件“%{id}”"),
            ("de", "Komponente '%{id}' wurde im Modell nicht gefunden"),
            ("es", "No se encontró el componente '%{id}' en el modelo"),
            ("fr", "Le composant '%{id}' est introuvable dans le modèle"),
            ("ja", "モデル内にコンポーネント '%{id}' が見つかりません"),
            ("ko", "모델에서 구성 요소 '%{id}'을(를) 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_global_setting_edit_conflict",
        HashMap::from([
            ("en", "Global setting '%{key}' changed during the edit"),
            ("zh", "全局设置“%{key}”在编辑期间发生了更改"),
            (
                "de",
                "Globale Einstellung '%{key}' wurde während der Bearbeitung geändert",
            ),
            ("es", "El ajuste global '%{key}' cambió durante la edición"),
            (
                "fr",
                "Le paramètre global '%{key}' a été modifié pendant l’édition",
            ),
            ("ja", "編集中にグローバル設定 '%{key}' が変更されました"),
            ("ko", "편집 중에 전역 설정 '%{key}'이(가) 변경되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_foreground_decoration_not_found",
        HashMap::from([
            (
                "en",
                "Foreground decoration '%{id}' was not found in the model",
            ),
            ("zh", "模型中未找到前景装饰“%{id}”"),
            (
                "de",
                "Vordergrunddekoration '%{id}' wurde im Modell nicht gefunden",
            ),
            (
                "es",
                "No se encontró la decoración de primer plano '%{id}' en el modelo",
            ),
            (
                "fr",
                "La décoration de premier plan '%{id}' est introuvable dans le modèle",
            ),
            ("ja", "モデル内に前景装飾 '%{id}' が見つかりません"),
            ("ko", "모델에서 전경 장식 '%{id}'을(를) 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_background_decoration_not_found",
        HashMap::from([
            (
                "en",
                "Background decoration '%{id}' was not found in the model",
            ),
            ("zh", "模型中未找到背景装饰“%{id}”"),
            (
                "de",
                "Hintergrunddekoration '%{id}' wurde im Modell nicht gefunden",
            ),
            (
                "es",
                "No se encontró la decoración de fondo '%{id}' en el modelo",
            ),
            (
                "fr",
                "La décoration d’arrière-plan '%{id}' est introuvable dans le modèle",
            ),
            ("ja", "モデル内に背景装飾 '%{id}' が見つかりません"),
            ("ko", "모델에서 배경 장식 '%{id}'을(를) 찾을 수 없습니다"),
        ]),
    );
}

/// Adds localized user-component editing errors and history labels.
fn add_component_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "design_component_no_saved_snapshot",
        HashMap::from([
            ("en", "This component has no saved state to revert to"),
            ("zh", "此组件没有可还原的已保存状态"),
            (
                "de",
                "Für diese Komponente gibt es keinen gespeicherten Stand zur Wiederherstellung",
            ),
            (
                "es",
                "Este componente no tiene un estado guardado al que volver",
            ),
            ("fr", "Ce composant n’a aucun état enregistré à restaurer"),
            (
                "ja",
                "このコンポーネントには復元できる保存済みの状態がありません",
            ),
            (
                "ko",
                "이 구성 요소에는 되돌릴 수 있는 저장된 상태가 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_foreground_decoration_not_found",
        HashMap::from([
            (
                "en",
                "Foreground decoration '%{id}' was not found in the component",
            ),
            ("zh", "组件中未找到前景装饰“%{id}”"),
            (
                "de",
                "Vordergrunddekoration '%{id}' wurde in der Komponente nicht gefunden",
            ),
            (
                "es",
                "No se encontró la decoración de primer plano '%{id}' en el componente",
            ),
            (
                "fr",
                "La décoration de premier plan '%{id}' est introuvable dans le composant",
            ),
            ("ja", "コンポーネント内に前景装飾 '%{id}' が見つかりません"),
            (
                "ko",
                "구성 요소에서 전경 장식 '%{id}'을(를) 찾을 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_background_decoration_not_found",
        HashMap::from([
            (
                "en",
                "Background decoration '%{id}' was not found in the component",
            ),
            ("zh", "组件中未找到背景装饰“%{id}”"),
            (
                "de",
                "Hintergrunddekoration '%{id}' wurde in der Komponente nicht gefunden",
            ),
            (
                "es",
                "No se encontró la decoración de fondo '%{id}' en el componente",
            ),
            (
                "fr",
                "La décoration d’arrière-plan '%{id}' est introuvable dans le composant",
            ),
            ("ja", "コンポーネント内に背景装飾 '%{id}' が見つかりません"),
            (
                "ko",
                "구성 요소에서 배경 장식 '%{id}'을(를) 찾을 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_instance_not_found",
        HashMap::from([
            ("en", "Internal component '%{id}' was not found"),
            ("zh", "未找到内部组件“%{id}”"),
            ("de", "Interne Komponente '%{id}' wurde nicht gefunden"),
            ("es", "No se encontró el componente interno '%{id}'"),
            ("fr", "Le composant interne '%{id}' est introuvable"),
            ("ja", "内部コンポーネント '%{id}' が見つかりません"),
            ("ko", "내부 구성 요소 '%{id}'을(를) 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_interface_component_not_found",
        HashMap::from([
            ("en", "Interface component '%{id}' was not found"),
            ("zh", "未找到接口组件“%{id}”"),
            (
                "de",
                "Schnittstellenkomponente '%{id}' wurde nicht gefunden",
            ),
            ("es", "No se encontró el componente de interfaz '%{id}'"),
            ("fr", "Le composant d’interface '%{id}' est introuvable"),
            (
                "ja",
                "インターフェースコンポーネント '%{id}' が見つかりません",
            ),
            ("ko", "인터페이스 구성 요소 '%{id}'을(를) 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_port_not_found",
        HashMap::from([
            ("en", "Exposed port '%{id}' was not found"),
            ("zh", "未找到公开端口“%{id}”"),
            ("de", "Freigegebener Port '%{id}' wurde nicht gefunden"),
            ("es", "No se encontró el puerto expuesto '%{id}'"),
            ("fr", "Le port exposé '%{id}' est introuvable"),
            ("ja", "公開ポート '%{id}' が見つかりません"),
            ("ko", "노출된 포트 '%{id}'을(를) 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_connection_not_found",
        HashMap::from([
            ("en", "Connection '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' was not found in the component"),
            ("zh", "组件中未找到连接“%{source_component}.%{source_port}” -> “%{destination_component}.%{destination_port}”"),
            ("de", "Verbindung '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' wurde in der Komponente nicht gefunden"),
            ("es", "No se encontró la conexión '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' en el componente"),
            ("fr", "La connexion '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' est introuvable dans le composant"),
            ("ja", "コンポーネント内に接続 '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}' が見つかりません"),
            ("ko", "구성 요소에서 연결 '%{source_component}.%{source_port}' -> '%{destination_component}.%{destination_port}'을(를) 찾을 수 없습니다"),
        ]),
    );
}

/// Adds translations for project messages to the provided translation map.
fn add_project_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "design_project_working_directory_resolve_failed",
        HashMap::from([
            (
                "en",
                "Could not resolve the project working directory: %{error}",
            ),
            ("zh", "无法解析项目工作目录：%{error}"),
            (
                "de",
                "Das Projektarbeitsverzeichnis konnte nicht aufgelöst werden: %{error}",
            ),
            (
                "es",
                "No se pudo resolver el directorio de trabajo del proyecto: %{error}",
            ),
            (
                "fr",
                "Impossible de résoudre le répertoire de travail du projet : %{error}",
            ),
            (
                "ja",
                "プロジェクトの作業ディレクトリを解決できませんでした: %{error}",
            ),
            (
                "ko",
                "프로젝트 작업 디렉터리를 확인할 수 없습니다: %{error}",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_project_create_working_directory_failed",
        HashMap::from([
            (
                "en",
                "Could not create the project working directory: %{error}",
            ),
            ("zh", "无法创建项目工作目录：%{error}"),
            (
                "de",
                "Das Projektarbeitsverzeichnis konnte nicht erstellt werden: %{error}",
            ),
            (
                "es",
                "No se pudo crear el directorio de trabajo del proyecto: %{error}",
            ),
            (
                "fr",
                "Impossible de créer le répertoire de travail du projet : %{error}",
            ),
            (
                "ja",
                "プロジェクトの作業ディレクトリを作成できませんでした: %{error}",
            ),
            ("ko", "프로젝트 작업 디렉터리를 만들 수 없습니다: %{error}"),
        ]),
    );
    translation_map.set_translation_key(
        "design_project_create_manifest_exists",
        HashMap::from([
            ("en", "A project manifest already exists at '%{path}'"),
            ("zh", "项目清单已存在于“%{path}”"),
            (
                "de",
                "Unter '%{path}' existiert bereits ein Projektmanifest",
            ),
            ("es", "Ya existe un manifiesto de proyecto en '%{path}'"),
            (
                "fr",
                "Un manifeste de projet existe déjà à l’emplacement '%{path}'",
            ),
            ("ja", "'%{path}' にプロジェクトマニフェストが既に存在します"),
            ("ko", "'%{path}'에 프로젝트 매니페스트가 이미 존재합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_project_create_manifest_check_failed",
        HashMap::from([
            (
                "en",
                "Could not check the project manifest at '%{path}': %{error}",
            ),
            ("zh", "无法检查位于“%{path}”的项目清单：%{error}"),
            (
                "de",
                "Das Projektmanifest unter '%{path}' konnte nicht geprüft werden: %{error}",
            ),
            (
                "es",
                "No se pudo comprobar el manifiesto del proyecto en '%{path}': %{error}",
            ),
            (
                "fr",
                "Impossible de vérifier le manifeste de projet à l’emplacement '%{path}' : %{error}",
            ),
            (
                "ja",
                "'%{path}' のプロジェクトマニフェストを確認できませんでした: %{error}",
            ),
            (
                "ko",
                "'%{path}'의 프로젝트 매니페스트를 확인할 수 없습니다: %{error}",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_project_version_invalid_format",
        HashMap::from([
            (
                "en",
                "Invalid package version: '%{version}'. Use major.minor.patch with integers from 0 to 65535 and no leading zeros",
            ),
            (
                "zh",
                "无效包版本：“%{version}”。请使用 major.minor.patch，各部分必须是 0 到 65535 的整数，且不能有前导零",
            ),
            (
                "de",
                "Ungültige Paketversion: '%{version}'. Verwenden Sie major.minor.patch mit Ganzzahlen von 0 bis 65535 ohne führende Nullen",
            ),
            (
                "es",
                "Versión de paquete no válida: '%{version}'. Use major.minor.patch con enteros de 0 a 65535 y sin ceros iniciales",
            ),
            (
                "fr",
                "Version de paquet non valide : '%{version}'. Utilisez major.minor.patch avec des entiers de 0 à 65535 sans zéros initiaux",
            ),
            (
                "ja",
                "無効なパッケージバージョン: '%{version}'。0 から 65535 までの整数を使用し、先頭にゼロを付けずに major.minor.patch の形式で指定してください",
            ),
            (
                "ko",
                "잘못된 패키지 버전: '%{version}'. 0부터 65535까지의 정수를 사용하고 앞에 0을 붙이지 않는 major.minor.patch 형식을 사용하세요",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "design_project_self_dependency",
        HashMap::from([
            ("en", "Project '%{key}' cannot depend on itself"),
            ("zh", "项目“%{key}”不能依赖自身"),
            (
                "de",
                "Das Projekt '%{key}' kann nicht von sich selbst abhängen",
            ),
            ("es", "El proyecto '%{key}' no puede depender de sí mismo"),
            ("fr", "Le projet '%{key}' ne peut pas dépendre de lui-même"),
            ("ja", "プロジェクト '%{key}' は自身に依存できません"),
            (
                "ko",
                "프로젝트 '%{key}'은(는) 자기 자신에 의존할 수 없습니다",
            ),
        ]),
    );
}
