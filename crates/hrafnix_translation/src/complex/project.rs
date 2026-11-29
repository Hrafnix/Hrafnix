use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for project messages to the provided translation map.
pub(crate) fn add_project_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "project_key_empty",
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
        "project_key_invalid_format",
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
        "project_version_invalid_format",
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
        "project_self_dependency",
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
