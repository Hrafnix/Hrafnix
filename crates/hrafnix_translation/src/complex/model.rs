use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds localized model editing errors.
pub(crate) fn add_model_translation_map(translation_map: &mut SharedStringTranslationMap) {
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
        "model_connection_index_out_of_bounds",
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
