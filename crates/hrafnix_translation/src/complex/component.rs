use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds localized user-component editing errors and history labels.
pub(crate) fn add_component_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "component_foreground_decoration_not_found",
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
        "component_background_decoration_not_found",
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
        "component_instance_not_found",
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
        "component_interface_component_not_found",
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
        "component_port_not_found",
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
        "component_connection_not_found",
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
        "component_connection_index_out_of_bounds",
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
    translation_map.set_translation_key(
        "component_edit_stale_revision",
        HashMap::from([
            ("en", "The component has changed since revision '%{revision}'; rebuild the edit"),
            ("zh", "组件在修订版本“%{revision}”后已更改；请重新构建编辑操作"),
            ("de", "Die Komponente wurde seit Revision '%{revision}' geändert; erstellen Sie die Bearbeitung neu"),
            ("es", "El componente ha cambiado desde la revisión '%{revision}'; vuelva a preparar la edición"),
            ("fr", "Le composant a changé depuis la révision « %{revision} » ; préparez de nouveau la modification"),
            ("ja", "リビジョン「%{revision}」以降にコンポーネントが変更されました。編集操作を作り直してください"),
            ("ko", "리비전 '%{revision}' 이후 구성 요소가 변경되었습니다. 편집 작업을 다시 구성하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "component_history_edit_metadata",
        HashMap::from([
            ("en", "Edit component metadata"),
            ("zh", "编辑组件元数据"),
            ("de", "Komponentenmetadaten bearbeiten"),
            ("es", "Editar metadatos del componente"),
            ("fr", "Modifier les métadonnées du composant"),
            ("ja", "コンポーネントのメタデータを編集"),
            ("ko", "구성 요소 메타데이터 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "component_history_edit_gui",
        HashMap::from([
            ("en", "Edit component appearance"),
            ("zh", "编辑组件外观"),
            ("de", "Komponentendarstellung bearbeiten"),
            ("es", "Editar la apariencia del componente"),
            ("fr", "Modifier l’apparence du composant"),
            ("ja", "コンポーネントの外観を編集"),
            ("ko", "구성 요소 모양 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "component_history_edit_ports",
        HashMap::from([
            ("en", "Edit exposed ports"),
            ("zh", "编辑外部端口"),
            ("de", "Externe Anschlüsse bearbeiten"),
            ("es", "Editar puertos expuestos"),
            ("fr", "Modifier les ports exposés"),
            ("ja", "公開ポートを編集"),
            ("ko", "외부 포트 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "component_history_edit_instances",
        HashMap::from([
            ("en", "Edit nested instances"),
            ("zh", "编辑嵌套实例"),
            ("de", "Verschachtelte Instanzen bearbeiten"),
            ("es", "Editar instancias anidadas"),
            ("fr", "Modifier les instances imbriquées"),
            ("ja", "入れ子のインスタンスを編集"),
            ("ko", "중첩 인스턴스 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "component_history_edit_interfaces",
        HashMap::from([
            ("en", "Edit interface nodes"),
            ("zh", "编辑接口节点"),
            ("de", "Schnittstellenknoten bearbeiten"),
            ("es", "Editar nodos de interfaz"),
            ("fr", "Modifier les nœuds d’interface"),
            ("ja", "インターフェースノードを編集"),
            ("ko", "인터페이스 노드 편집"),
        ]),
    );
    translation_map.set_translation_key(
        "component_history_edit_connections",
        HashMap::from([
            ("en", "Edit internal connections"),
            ("zh", "编辑内部连接"),
            ("de", "Interne Verbindungen bearbeiten"),
            ("es", "Editar conexiones internas"),
            ("fr", "Modifier les connexions internes"),
            ("ja", "内部接続を編集"),
            ("ko", "내부 연결 편집"),
        ]),
    );
}
