use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds localized user-component editing errors and history labels.
pub(crate) fn add_component_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "component_no_saved_snapshot",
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
}
