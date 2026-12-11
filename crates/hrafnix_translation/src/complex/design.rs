use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds diagnostics shared by model and component authoring.
pub(crate) fn add_design_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "design_fork_same_destination",
        HashMap::from([
            ("en", "Fork destination '%{path}' must differ from the source document's destination"),
            ("zh", "副本目标“%{path}”必须与源文档的目标不同"),
            ("de", "Das Ziel der Kopie '%{path}' muss sich vom Ziel des Quelldokuments unterscheiden"),
            ("es", "El destino de la copia '%{path}' debe ser distinto del destino del documento original"),
            ("fr", "La destination de la copie '%{path}' doit être différente de celle du document source"),
            ("ja", "複製先 '%{path}' は元のドキュメントの保存先と異なる必要があります"),
            ("ko", "복사본 대상 '%{path}'은(는) 원본 문서의 대상과 달라야 합니다"),
        ]),
    );
}
