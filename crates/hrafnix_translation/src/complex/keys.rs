use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for key validation diagnostics.
pub(crate) fn add_keys_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "keys_file_name_key_empty",
        HashMap::from([
            ("en", "Invalid file name key: file name key cannot be empty"),
            ("zh", "无效文件名键：文件名键不能为空"),
            (
                "de",
                "Ungültiger Dateinamenschlüssel: Der Dateinamenschlüssel darf nicht leer sein",
            ),
            (
                "es",
                "Clave de nombre de archivo no válida: la clave de nombre de archivo no puede estar vacía",
            ),
            (
                "fr",
                "Clé de nom de fichier non valide : la clé de nom de fichier ne peut pas être vide",
            ),
            (
                "ja",
                "無効なファイル名キー: ファイル名キーを空にすることはできません",
            ),
            (
                "ko",
                "잘못된 파일 이름 키: 파일 이름 키는 비워둘 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "keys_file_name_key_invalid_format",
        HashMap::from([
            (
                "en",
                "Invalid file name key: '%{key}'. Must have 1-64 characters, start with a-z and contain only a-z, 0-9, _ and -. Reserved device names are not allowed",
            ),
            (
                "zh",
                "无效文件名键：“%{key}”。必须包含 1-64 个字符，以 a-z 开头，且只能包含 a-z、0-9、_ 和 -。不允许使用保留设备名称",
            ),
            (
                "de",
                "Ungültiger Dateinamenschlüssel: '%{key}'. Muss 1-64 Zeichen lang sein, mit a-z beginnen und darf nur a-z, 0-9, _ und - enthalten. Reservierte Gerätenamen sind nicht erlaubt",
            ),
            (
                "es",
                "Clave de nombre de archivo no válida: '%{key}'. Debe tener 1-64 caracteres, comenzar con a-z y contener solo a-z, 0-9, _ y -. No se permiten nombres de dispositivos reservados",
            ),
            (
                "fr",
                "Clé de nom de fichier non valide : '%{key}'. Doit comporter 1-64 caractères, commencer par a-z et ne contenir que a-z, 0-9, _ et -. Les noms de périphériques réservés sont interdits",
            ),
            (
                "ja",
                "無効なファイル名キー: '%{key}'。1-64 文字で、a-z で始まり、a-z、0-9、_、- のみを含める必要があります。予約済みデバイス名は使用できません",
            ),
            (
                "ko",
                "잘못된 파일 이름 키: '%{key}'. 1-64자이며 a-z로 시작하고 a-z, 0-9, _, -만 포함해야 합니다. 예약된 장치 이름은 사용할 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "keys_identifier_empty",
        HashMap::from([
            ("en", "Invalid key: key cannot be empty"),
            ("zh", "无效键：键不能为空"),
            (
                "de",
                "Ungültiger Schlüssel: Der Schlüssel darf nicht leer sein",
            ),
            ("es", "Clave no válida: la clave no puede estar vacía"),
            ("fr", "Clé non valide : la clé ne peut pas être vide"),
            ("ja", "無効なキー: キーを空にすることはできません"),
            ("ko", "잘못된 키: 키는 비워둘 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "keys_identifier_invalid_character",
        HashMap::from([
            (
                "en",
                "Invalid key: '%{key}'. Keys must only contain a-z, 0-9 and _",
            ),
            ("zh", "无效键：“%{key}”。键只能包含 a-z、0-9 和 _"),
            (
                "de",
                "Ungültiger Schlüssel: '%{key}'. Schlüssel dürfen nur a-z, 0-9 und _ enthalten",
            ),
            (
                "es",
                "Clave no válida: '%{key}'. Las claves solo pueden contener a-z, 0-9 y _",
            ),
            (
                "fr",
                "Clé non valide : '%{key}'. Les clés ne peuvent contenir que a-z, 0-9 et _",
            ),
            (
                "ja",
                "無効なキー: '%{key}'。キーには a-z、0-9、_ のみを使用できます",
            ),
            (
                "ko",
                "잘못된 키: '%{key}'. 키에는 a-z, 0-9 및 _만 사용할 수 있습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "keys_identifier_invalid_prefix",
        HashMap::from([
            (
                "en",
                "Invalid key: '%{key}'. Key is missing the required prefix",
            ),
            ("zh", "无效键：“%{key}”。键缺少必需的前缀"),
            (
                "de",
                "Ungültiger Schlüssel: '%{key}'. Dem Schlüssel fehlt das erforderliche Präfix",
            ),
            (
                "es",
                "Clave no válida: '%{key}'. Falta el prefijo obligatorio en la clave",
            ),
            (
                "fr",
                "Clé non valide : '%{key}'. Il manque le préfixe requis à la clé",
            ),
            ("ja", "無効なキー: '%{key}'。必要な接頭辞がありません"),
            ("ko", "잘못된 키: '%{key}'. 필요한 접두사가 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "keys_identifier_reserved",
        HashMap::from([
            ("en", "Key reserved: %{key}"),
            ("zh", "键已保留：%{key}"),
            ("de", "Schlüssel reserviert: %{key}"),
            ("es", "Clave reservada: %{key}"),
            ("fr", "Clé réservée : %{key}"),
            ("ja", "キーは予約済みです: %{key}"),
            ("ko", "예약된 키: %{key}"),
        ]),
    );
    translation_map.set_translation_key(
        "keys_project_key_empty",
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
        "keys_project_key_invalid_format",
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
}
