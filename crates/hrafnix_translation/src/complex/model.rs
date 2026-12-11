use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds model editing diagnostics.
pub(crate) fn add_model_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "model_connection_index_out_of_bounds",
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
        "model_connection_not_found",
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
        "model_component_not_found",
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
        "model_foreground_decoration_not_found",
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
        "model_background_decoration_not_found",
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
    translation_map.set_translation_key(
        "design_connection_stale_revision",
        HashMap::from([
            ("en", "The document has changed since revision '%{revision}'; select the connection again"),
            ("zh", "文档在修订版本“%{revision}”后已更改；请重新选择连接"),
            ("de", "Das Dokument wurde seit Revision '%{revision}' geändert; wählen Sie die Verbindung erneut aus"),
            ("es", "El documento ha cambiado desde la revisión '%{revision}'; vuelva a seleccionar la conexión"),
            ("fr", "Le document a changé depuis la révision « %{revision} » ; sélectionnez de nouveau la connexion"),
            ("ja", "リビジョン「%{revision}」以降に文書が変更されました。接続を選び直してください"),
            ("ko", "리비전 '%{revision}' 이후 문서가 변경되었습니다. 연결을 다시 선택하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "design_connection_removed_in_edit",
        HashMap::from([
            ("en", "Connection at original index '%{index}' was already removed in this edit"),
            ("zh", "原始索引“%{index}”处的连接已在本次编辑中删除"),
            ("de", "Die Verbindung am ursprünglichen Index '%{index}' wurde in dieser Bearbeitung bereits entfernt"),
            ("es", "La conexión en el índice original '%{index}' ya se eliminó en esta edición"),
            ("fr", "La connexion à l’indice d’origine « %{index} » a déjà été supprimée dans cette modification"),
            ("ja", "元のインデックス「%{index}」の接続は、この編集ですでに削除されています"),
            ("ko", "원래 인덱스 '%{index}'의 연결은 이 편집에서 이미 제거되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "model_connection_stale_revision",
        HashMap::from([
            ("en", "The model has changed since revision '%{revision}'; select the connection again"),
            ("zh", "模型在修订版本“%{revision}”后已更改；请重新选择连接"),
            ("de", "Das Modell wurde seit Revision '%{revision}' geändert; wählen Sie die Verbindung erneut aus"),
            ("es", "El modelo ha cambiado desde la revisión '%{revision}'; vuelva a seleccionar la conexión"),
            ("fr", "Le modèle a changé depuis la révision « %{revision} » ; sélectionnez de nouveau la connexion"),
            ("ja", "リビジョン「%{revision}」以降にモデルが変更されました。接続を選び直してください"),
            ("ko", "리비전 '%{revision}' 이후 모델이 변경되었습니다. 연결을 다시 선택하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "model_connection_index_endpoint_mismatch",
        HashMap::from([
            (
                "en",
                "Connection at index '%{index}' does not match the specified endpoints",
            ),
            ("zh", "索引“%{index}”处的连接与指定的端点不匹配"),
            (
                "de",
                "Die Verbindung an Index '%{index}' hat nicht die angegebenen Endpunkte",
            ),
            (
                "es",
                "La conexión en el índice '%{index}' no coincide con los extremos especificados",
            ),
            (
                "fr",
                "La connexion à l’indice « %{index} » ne correspond pas aux extrémités spécifiées",
            ),
            (
                "ja",
                "インデックス「%{index}」の接続は指定された端点と一致しません",
            ),
            (
                "ko",
                "인덱스 '%{index}'의 연결이 지정된 끝점과 일치하지 않습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "model_connection_ambiguous",
        HashMap::from([
            ("en", "Multiple connections match '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}'; specify an index"),
            ("zh", "多个连接匹配“%{from_component}.%{from_port}” -> “%{to_component}.%{to_port}”；请指定索引"),
            ("de", "Mehrere Verbindungen entsprechen '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}'; geben Sie einen Index an"),
            ("es", "Varias conexiones coinciden con '%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}'; especifique un índice"),
            ("fr", "Plusieurs connexions correspondent à « %{from_component}.%{from_port} » -> « %{to_component}.%{to_port} » ; indiquez un indice"),
            ("ja", "「%{from_component}.%{from_port}」 -> 「%{to_component}.%{to_port}」に一致する接続が複数あります。インデックスを指定してください"),
            ("ko", "'%{from_component}.%{from_port}' -> '%{to_component}.%{to_port}'에 해당하는 연결이 여러 개입니다. 인덱스를 지정하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_undo_target_unavailable",
        HashMap::from([
            ("en", "Revision '%{revision}' is not reachable by undo"),
            ("zh", "无法通过撤销到达修订版本“%{revision}”"),
            (
                "de",
                "Revision '%{revision}' ist durch Rückgängigmachen nicht erreichbar",
            ),
            (
                "es",
                "No se puede llegar a la revisión '%{revision}' deshaciendo cambios",
            ),
            (
                "fr",
                "Impossible d’atteindre la révision « %{revision} » en annulant des modifications",
            ),
            (
                "ja",
                "元に戻す操作ではリビジョン「%{revision}」に移動できません",
            ),
            (
                "ko",
                "실행 취소로 리비전 '%{revision}'에 도달할 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_redo_target_unavailable",
        HashMap::from([
            ("en", "Revision '%{revision}' is not reachable by redo"),
            ("zh", "无法通过重做到达修订版本“%{revision}”"),
            ("de", "Revision '%{revision}' ist durch Wiederholen nicht erreichbar"),
            ("es", "No se puede llegar a la revisión '%{revision}' rehaciendo cambios"),
            ("fr", "Impossible d’atteindre la révision « %{revision} » en rétablissant des modifications"),
            ("ja", "やり直し操作ではリビジョン「%{revision}」に移動できません"),
            ("ko", "다시 실행으로 리비전 '%{revision}'에 도달할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_edit_metadata",
        HashMap::from([
            ("en", "Edit model metadata"),
            ("zh", "编辑模型元数据"),
            ("de", "Modellmetadaten bearbeiten"),
            ("es", "Editar metadatos del modelo"),
            ("fr", "Modifier les métadonnées du modèle"),
            ("ja", "モデルのメタデータを編集"),
            ("ko", "모델 메타데이터 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_edit_foreground",
        HashMap::from([
            ("en", "Edit foreground decorations"),
            ("zh", "编辑前景装饰"),
            ("de", "Vordergrunddekorationen bearbeiten"),
            ("es", "Editar adornos de primer plano"),
            ("fr", "Modifier les décorations de premier plan"),
            ("ja", "前景の装飾を編集"),
            ("ko", "전경 장식 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_edit_background",
        HashMap::from([
            ("en", "Edit background decorations"),
            ("zh", "编辑背景装饰"),
            ("de", "Hintergrunddekorationen bearbeiten"),
            ("es", "Editar adornos de fondo"),
            ("fr", "Modifier les décorations d’arrière-plan"),
            ("ja", "背景の装飾を編集"),
            ("ko", "배경 장식 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_edit_global_settings",
        HashMap::from([
            ("en", "Edit global settings"),
            ("zh", "编辑全局设置"),
            ("de", "Globale Einstellungen bearbeiten"),
            ("es", "Editar ajustes globales"),
            ("fr", "Modifier les paramètres globaux"),
            ("ja", "グローバル設定を編集"),
            ("ko", "전역 설정 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_edit_translations",
        HashMap::from([
            ("en", "Edit translations"),
            ("zh", "编辑翻译"),
            ("de", "Übersetzungen bearbeiten"),
            ("es", "Editar traducciones"),
            ("fr", "Modifier les traductions"),
            ("ja", "翻訳を編集"),
            ("ko", "번역 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_edit_parameters",
        HashMap::from([
            ("en", "Edit parameter definitions"),
            ("zh", "编辑参数定义"),
            ("de", "Parameterdefinitionen bearbeiten"),
            ("es", "Editar definiciones de parámetros"),
            ("fr", "Modifier les définitions de paramètres"),
            ("ja", "パラメーター定義を編集"),
            ("ko", "매개변수 정의 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_edit_variables",
        HashMap::from([
            ("en", "Edit variable definitions"),
            ("zh", "编辑变量定义"),
            ("de", "Variablendefinitionen bearbeiten"),
            ("es", "Editar definiciones de variables"),
            ("fr", "Modifier les définitions de variables"),
            ("ja", "変数定義を編集"),
            ("ko", "변수 정의 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_add_component",
        HashMap::from([
            ("en", "Add component"),
            ("zh", "添加组件"),
            ("de", "Komponente hinzufügen"),
            ("es", "Añadir componente"),
            ("fr", "Ajouter un composant"),
            ("ja", "コンポーネントを追加"),
            ("ko", "구성 요소 추가"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_update_component",
        HashMap::from([
            ("en", "Update component"),
            ("zh", "更新组件"),
            ("de", "Komponente aktualisieren"),
            ("es", "Actualizar componente"),
            ("fr", "Mettre à jour un composant"),
            ("ja", "コンポーネントを更新"),
            ("ko", "구성 요소 업데이트"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_rename_component",
        HashMap::from([
            ("en", "Rename component"),
            ("zh", "重命名组件"),
            ("de", "Komponente umbenennen"),
            ("es", "Renombrar componente"),
            ("fr", "Renommer un composant"),
            ("ja", "コンポーネントの名前を変更"),
            ("ko", "구성 요소 이름 변경"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_remove_component",
        HashMap::from([
            ("en", "Remove component"),
            ("zh", "移除组件"),
            ("de", "Komponente entfernen"),
            ("es", "Eliminar componente"),
            ("fr", "Supprimer un composant"),
            ("ja", "コンポーネントを削除"),
            ("ko", "구성 요소 제거"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_replace_components",
        HashMap::from([
            ("en", "Replace components"),
            ("zh", "替换组件"),
            ("de", "Komponenten ersetzen"),
            ("es", "Reemplazar componentes"),
            ("fr", "Remplacer les composants"),
            ("ja", "コンポーネントを置き換え"),
            ("ko", "구성 요소 교체"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_add_connection",
        HashMap::from([
            ("en", "Add connection"),
            ("zh", "添加连接"),
            ("de", "Verbindung hinzufügen"),
            ("es", "Añadir conexión"),
            ("fr", "Ajouter une connexion"),
            ("ja", "接続を追加"),
            ("ko", "연결 추가"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_update_connection",
        HashMap::from([
            ("en", "Update connection route"),
            ("zh", "更新连接路径"),
            ("de", "Verbindungsverlauf ändern"),
            ("es", "Modificar el trazado de la conexión"),
            ("fr", "Modifier le tracé de la connexion"),
            ("ja", "接続経路を変更"),
            ("ko", "연결 경로 변경"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_remove_connection",
        HashMap::from([
            ("en", "Remove connection"),
            ("zh", "移除连接"),
            ("de", "Verbindung entfernen"),
            ("es", "Eliminar conexión"),
            ("fr", "Supprimer une connexion"),
            ("ja", "接続を削除"),
            ("ko", "연결 제거"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_replace_connections",
        HashMap::from([
            ("en", "Replace connections"),
            ("zh", "替换连接"),
            ("de", "Verbindungen ersetzen"),
            ("es", "Reemplazar conexiones"),
            ("fr", "Remplacer les connexions"),
            ("ja", "接続を置き換え"),
            ("ko", "연결 교체"),
        ]),
    );
    translation_map.set_translation_key(
        "model_edit_stale_revision",
        HashMap::from([
            ("en", "The model has changed since revision '%{revision}'; rebuild the edit"),
            ("zh", "模型在修订版本“%{revision}”后已更改；请重新构建编辑操作"),
            ("de", "Das Modell wurde seit Revision '%{revision}' geändert; erstellen Sie die Bearbeitung neu"),
            ("es", "El modelo ha cambiado desde la revisión '%{revision}'; vuelva a preparar la edición"),
            ("fr", "Le modèle a changé depuis la révision « %{revision} » ; préparez de nouveau la modification"),
            ("ja", "リビジョン「%{revision}」以降にモデルが変更されました。編集操作を作り直してください"),
            ("ko", "리비전 '%{revision}' 이후 모델이 변경되었습니다. 편집 작업을 다시 구성하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "model_history_paste_selection",
        HashMap::from([
            ("en", "Paste selection"),
            ("zh", "粘贴选区"),
            ("de", "Auswahl einfügen"),
            ("es", "Pegar selección"),
            ("fr", "Coller la sélection"),
            ("ja", "選択範囲を貼り付け"),
            ("ko", "선택 항목 붙여넣기"),
        ]),
    );
}
