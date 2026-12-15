use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds localized design messages for models, components, and projects.
pub(crate) fn add_design_translation_map(translation_map: &mut SharedStringTranslationMap) {
    add_model_translation_map(translation_map);
    add_component_translation_map(translation_map);
    add_project_translation_map(translation_map);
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
        "design_model_connection_index_out_of_bounds",
        HashMap::from([
            ("en", "Connection index %{index} is out of bounds"),
            ("zh", "连接索引 %{index} 超出范围"),
            (
                "de",
                "Verbindungsindex %{index} liegt außerhalb des gültigen Bereichs",
            ),
            ("es", "El índice de conexión %{index} está fuera de rango"),
            ("fr", "L’indice de connexion %{index} est hors limites"),
            ("ja", "接続インデックス %{index} が範囲外です"),
            ("ko", "연결 인덱스 %{index}이(가) 범위를 벗어났습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_model_connection_not_found",
        HashMap::from([
            (
                "en",
                "Connection '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' was not found in the model",
            ),
            (
                "zh",
                "模型中未找到连接“%{from_component}.%{from_port}” -> “%{to_component}.%{to_port}”",
            ),
            (
                "de",
                "Verbindung '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' wurde im Modell nicht gefunden",
            ),
            (
                "es",
                "No se encontró la conexión '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' en el modelo",
            ),
            (
                "fr",
                "La connexion '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' est introuvable dans le modèle",
            ),
            (
                "ja",
                "モデル内に接続 '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' が見つかりません",
            ),
            (
                "ko",
                "모델에서 연결 '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}'을(를) 찾을 수 없습니다",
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
            ("fr", "Le composant d'interface '%{id}' est introuvable"),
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
            ("zh", "未找到外部端口“%{id}”"),
            ("de", "Exponierter Port '%{id}' wurde nicht gefunden"),
            ("es", "No se encontró el puerto expuesto '%{id}'"),
            ("fr", "Le port exposé '%{id}' est introuvable"),
            ("ja", "公開ポート '%{id}' が見つかりません"),
            ("ko", "노출된 포트 '%{id}'을(를) 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_connection_not_found",
        HashMap::from([
            ("en", "Connection '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' was not found in the component"),
            ("zh", "组件中未找到连接“%{from_component}.%{from_port}” -> “%{to_component}.%{to_port}”"),
            ("de", "Verbindung '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' wurde in der Komponente nicht gefunden"),
            ("es", "No se encontró la conexión '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' en el componente"),
            ("fr", "La connexion '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' est introuvable dans le composant"),
            ("ja", "コンポーネント内に接続 '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}' が見つかりません"),
            ("ko", "구성 요소에서 연결 '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}'을(를) 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_component_connection_index_out_of_bounds",
        HashMap::from([
            ("en", "Connection index '%{index}' is out of bounds"),
            ("zh", "连接索引“%{index}”超出范围"),
            (
                "de",
                "Verbindungsindex '%{index}' liegt außerhalb des gültigen Bereichs",
            ),
            (
                "es",
                "El índice de conexión '%{index}' está fuera de los límites",
            ),
            ("fr", "L'indice de connexion '%{index}' est hors limites"),
            ("ja", "接続インデックス '%{index}' は範囲外です"),
            ("ko", "연결 인덱스 '%{index}'이(가) 범위를 벗어났습니다"),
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
                "Un manifeste de projet existe déjà à l'emplacement '%{path}'",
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
                "Impossible de vérifier le manifeste de projet à l'emplacement '%{path}' : %{error}",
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
        "design_project_key_empty",
        HashMap::from([
            ("en", "Invalid project key: project key cannot be empty"),
            ("zh", "无效项目键：项目键不能为空"),
            (
                "de",
                "Ungültiger Projektschlüssel: Der Projektschlüssel darf nicht leer sein",
            ),
            (
                "es",
                "Clave de proyecto no válida: la clave de proyecto no puede estar vacía",
            ),
            (
                "fr",
                "Clé de projet non valide : la clé de projet ne peut pas être vide",
            ),
            (
                "ja",
                "無効なプロジェクトキー: プロジェクトキーを空にすることはできません",
            ),
            ("ko", "잘못된 프로젝트 키: 프로젝트 키는 비워둘 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "design_project_key_invalid_format",
        HashMap::from([
            (
                "en",
                "Invalid project key: '%{key}'. Use name or @scope/name; each segment must have 1-64 characters, start with a-z and contain only a-z, 0-9, _ and -. Reserved device names are not allowed",
            ),
            (
                "zh",
                "无效项目键：“%{key}”。请使用 name 或 @scope/name；每段必须包含 1-64 个字符，以 a-z 开头，且只能包含 a-z、0-9、_ 和 -。不允许使用保留设备名称",
            ),
            (
                "de",
                "Ungültiger Projektschlüssel: '%{key}'. Verwenden Sie name oder @scope/name; jeder Teil muss 1-64 Zeichen lang sein, mit a-z beginnen und darf nur a-z, 0-9, _ und - enthalten. Reservierte Gerätenamen sind nicht erlaubt",
            ),
            (
                "es",
                "Clave de proyecto no válida: '%{key}'. Use name o @scope/name; cada segmento debe tener 1-64 caracteres, comenzar con a-z y contener solo a-z, 0-9, _ y -. No se permiten nombres de dispositivos reservados",
            ),
            (
                "fr",
                "Clé de projet non valide : '%{key}'. Utilisez name ou @scope/name ; chaque segment doit comporter 1-64 caractères, commencer par a-z et ne contenir que a-z, 0-9, _ et -. Les noms de périphériques réservés sont interdits",
            ),
            (
                "ja",
                "無効なプロジェクトキー: '%{key}'。name または @scope/name を使用してください。各部分は 1-64 文字で、a-z で始まり、a-z、0-9、_、- のみを含める必要があります。予約済みデバイス名は使用できません",
            ),
            (
                "ko",
                "잘못된 프로젝트 키: '%{key}'. name 또는 @scope/name을 사용하세요. 각 부분은 1-64자이며 a-z로 시작하고 a-z, 0-9, _, -만 포함해야 합니다. 예약된 장치 이름은 사용할 수 없습니다",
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
