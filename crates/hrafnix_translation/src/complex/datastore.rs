use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for datastore messages to the provided translation map.
pub(crate) fn add_datastore_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "datastore_key_conflict",
        HashMap::from([
            ("en", "Key conflict: %{key}"),
            ("zh", "键冲突：%{key}"),
            ("de", "Schlüsselkonflikt: %{key}"),
            ("es", "Conflicto de clave: %{key}"),
            ("fr", "Conflit de clé : %{key}"),
            ("ja", "キーの競合: %{key}"),
            ("ko", "키 충돌: %{key}"),
        ]),
    );
    translation_map.set_translation_key(
        "datastore_key_not_found",
        HashMap::from([
            ("en", "Key not found"),
            ("zh", "未找到键"),
            ("de", "Schlüssel nicht gefunden"),
            ("es", "Clave no encontrada"),
            ("fr", "Clé introuvable"),
            ("ja", "キーが見つかりません"),
            ("ko", "키를 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "datastore_index_not_found",
        HashMap::from([
            ("en", "Index not found"),
            ("zh", "未找到索引"),
            ("de", "Index nicht gefunden"),
            ("es", "Índice no encontrado"),
            ("fr", "Index introuvable"),
            ("ja", "インデックスが見つかりません"),
            ("ko", "인덱스를 찾을 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "datastore_schema_mismatch",
        HashMap::from([
            ("en", "Map items must all use the same entry schema"),
            ("zh", "映射项必须全部使用相同的条目模式"),
            (
                "de",
                "Alle Map-Elemente müssen dasselbe Eintragsschema verwenden",
            ),
            (
                "es",
                "Todos los elementos del mapa deben usar el mismo esquema de entrada",
            ),
            (
                "fr",
                "Tous les éléments du dictionnaire doivent utiliser le même schéma d’entrée",
            ),
            (
                "ja",
                "マップ項目はすべて同じエントリスキーマを使用する必要があります",
            ),
            ("ko", "맵 항목은 모두 동일한 항목 스키마를 사용해야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "datastore_missing_schema",
        HashMap::from([
            ("en", "Missing schema"),
            ("zh", "缺少模式"),
            ("de", "Schema fehlt"),
            ("es", "Falta el esquema"),
            ("fr", "Schéma manquant"),
            ("ja", "スキーマがありません"),
            ("ko", "스키마가 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "datastore_map_value_set_not_supported",
        HashMap::from([
            (
                "en",
                "Cannot set a value for a map item directly. Use the appropriate methods to modify the map.",
            ),
            (
                "zh",
                "不能直接为映射项设置值。请使用相应的方法修改映射。",
            ),
            (
                "de",
                "Ein Wert für ein Map-Element kann nicht direkt gesetzt werden. Verwenden Sie die entsprechenden Methoden, um die Map zu ändern.",
            ),
            (
                "es",
                "No se puede establecer directamente un valor para un elemento del mapa. Use los métodos adecuados para modificar el mapa.",
            ),
            (
                "fr",
                "Impossible de définir directement une valeur pour un élément du dictionnaire. Utilisez les méthodes appropriées pour modifier le dictionnaire.",
            ),
            (
                "ja",
                "マップ項目の値を直接設定することはできません。マップを変更するには適切なメソッドを使用してください。",
            ),
            (
                "ko",
                "맵 항목의 값을 직접 설정할 수 없습니다. 맵을 수정하려면 적절한 메서드를 사용하세요.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "datastore_tab_or_separator_value_set_not_supported",
        HashMap::from([
            ("en", "Cannot set a value for a tab or separator item."),
            ("zh", "不能为选项卡或分隔符项设置值。"),
            (
                "de",
                "Für ein Registerkarten- oder Trennelement kann kein Wert gesetzt werden.",
            ),
            (
                "es",
                "No se puede establecer un valor para un elemento de pestaña o separador.",
            ),
            (
                "fr",
                "Impossible de définir une valeur pour un élément d’onglet ou de séparateur.",
            ),
            ("ja", "タブまたは区切り項目に値を設定することはできません。"),
            ("ko", "탭 또는 구분 기호 항목의 값을 설정할 수 없습니다."),
        ]),
    );
}
