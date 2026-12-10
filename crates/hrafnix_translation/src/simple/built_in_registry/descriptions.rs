//! Built-in component, parameter, and port descriptions use English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for built-in component, parameter, and port descriptions.
pub(super) fn add_descriptions_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "A stationary boundary for translational mechanical motion.",
        HashMap::from([
            (
                "en",
                "A stationary boundary for translational mechanical motion.",
            ),
            ("zh", "平移机械运动的固定边界。"),
            (
                "de",
                "Eine ortsfeste Begrenzung für translatorische mechanische Bewegung.",
            ),
            (
                "es",
                "Un límite fijo para el movimiento mecánico de traslación.",
            ),
            (
                "fr",
                "Une limite fixe pour le mouvement mécanique de translation.",
            ),
            ("ja", "並進機械運動の固定境界。"),
            ("ko", "병진 기계 운동의 고정 경계."),
        ]),
    );
    translation_map.set_translation_key(
        "A linear spring connecting two translational mechanical attachment points.",
        HashMap::from([
            ("en", "A linear spring connecting two translational mechanical attachment points."),
            ("zh", "连接两个平移机械连接点的线性弹簧。"),
            ("de", "Eine lineare Feder zwischen zwei translatorischen mechanischen Anschlusspunkten."),
            ("es", "Un resorte lineal que conecta dos puntos de conexión mecánicos de traslación."),
            ("fr", "Un ressort linéaire reliant deux points de raccordement mécaniques en translation."),
            ("ja", "2つの並進機械接続点をつなぐ線形ばね。"),
            ("ko", "두 병진 기계 연결점을 연결하는 선형 스프링."),
        ]),
    );
    translation_map.set_translation_key(
        "A translating mass with two mechanical attachment points.",
        HashMap::from([
            (
                "en",
                "A translating mass with two mechanical attachment points.",
            ),
            ("zh", "具有两个机械连接点的平移质量块。"),
            (
                "de",
                "Eine translatorisch bewegte Masse mit zwei mechanischen Anschlusspunkten.",
            ),
            (
                "es",
                "Una masa en traslación con dos puntos de conexión mecánicos.",
            ),
            (
                "fr",
                "Une masse en translation avec deux points de raccordement mécaniques.",
            ),
            ("ja", "2つの機械接続点を持つ並進質量。"),
            ("ko", "두 기계 연결점을 가진 병진 질량."),
        ]),
    );
    translation_map.set_translation_key(
        "Multiplies a scalar input by a constant gain.",
        HashMap::from([
            ("en", "Multiplies a scalar input by a constant gain."),
            ("zh", "将标量输入乘以恒定增益。"),
            (
                "de",
                "Multipliziert einen skalaren Eingang mit einer konstanten Verstärkung.",
            ),
            (
                "es",
                "Multiplica una entrada escalar por una ganancia constante.",
            ),
            ("fr", "Multiplie une entrée scalaire par un gain constant."),
            ("ja", "スカラー入力に一定のゲインを掛けます。"),
            ("ko", "스칼라 입력에 일정한 이득을 곱합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Attachment",
        HashMap::from([
            ("en", "Attachment"),
            ("zh", "连接点"),
            ("de", "Anschluss"),
            ("es", "Punto de conexión"),
            ("fr", "Point de raccordement"),
            ("ja", "接続点"),
            ("ko", "연결점"),
        ]),
    );
    translation_map.set_translation_key(
        "Fixed position",
        HashMap::from([
            ("en", "Fixed position"),
            ("zh", "固定位置"),
            ("de", "Feste Position"),
            ("es", "Posición fija"),
            ("fr", "Position fixe"),
            ("ja", "固定位置"),
            ("ko", "고정 위치"),
        ]),
    );
    translation_map.set_translation_key(
        "Initial position",
        HashMap::from([
            ("en", "Initial position"),
            ("zh", "初始位置"),
            ("de", "Anfangsposition"),
            ("es", "Posición inicial"),
            ("fr", "Position initiale"),
            ("ja", "初期位置"),
            ("ko", "초기 위치"),
        ]),
    );
    translation_map.set_translation_key(
        "Initial velocity",
        HashMap::from([
            ("en", "Initial velocity"),
            ("zh", "初始速度"),
            ("de", "Anfangsgeschwindigkeit"),
            ("es", "Velocidad inicial"),
            ("fr", "Vitesse initiale"),
            ("ja", "初期速度"),
            ("ko", "초기 속도"),
        ]),
    );
    translation_map.set_translation_key(
        "Input",
        HashMap::from([
            ("en", "Input"),
            ("zh", "输入"),
            ("de", "Eingang"),
            ("es", "Entrada"),
            ("fr", "Entrée"),
            ("ja", "入力"),
            ("ko", "입력"),
        ]),
    );
    translation_map.set_translation_key(
        "Left attachment",
        HashMap::from([
            ("en", "Left attachment"),
            ("zh", "左连接点"),
            ("de", "Linker Anschluss"),
            ("es", "Punto de conexión izquierdo"),
            ("fr", "Point de raccordement gauche"),
            ("ja", "左接続点"),
            ("ko", "왼쪽 연결점"),
        ]),
    );
    translation_map.set_translation_key(
        "Left end",
        HashMap::from([
            ("en", "Left end"),
            ("zh", "左端"),
            ("de", "Linkes Ende"),
            ("es", "Extremo izquierdo"),
            ("fr", "Extrémité gauche"),
            ("ja", "左端"),
            ("ko", "왼쪽 끝"),
        ]),
    );
    translation_map.set_translation_key(
        "Output",
        HashMap::from([
            ("en", "Output"),
            ("zh", "输出"),
            ("de", "Ausgang"),
            ("es", "Salida"),
            ("fr", "Sortie"),
            ("ja", "出力"),
            ("ko", "출력"),
        ]),
    );
    translation_map.set_translation_key(
        "Right attachment",
        HashMap::from([
            ("en", "Right attachment"),
            ("zh", "右连接点"),
            ("de", "Rechter Anschluss"),
            ("es", "Punto de conexión derecho"),
            ("fr", "Point de raccordement droit"),
            ("ja", "右接続点"),
            ("ko", "오른쪽 연결점"),
        ]),
    );
    translation_map.set_translation_key(
        "Right end",
        HashMap::from([
            ("en", "Right end"),
            ("zh", "右端"),
            ("de", "Rechtes Ende"),
            ("es", "Extremo derecho"),
            ("fr", "Extrémité droite"),
            ("ja", "右端"),
            ("ko", "오른쪽 끝"),
        ]),
    );
    translation_map.set_translation_key(
        "Stiffness",
        HashMap::from([
            ("en", "Stiffness"),
            ("zh", "刚度"),
            ("de", "Steifigkeit"),
            ("es", "Rigidez"),
            ("fr", "Raideur"),
            ("ja", "剛性"),
            ("ko", "강성"),
        ]),
    );
    translation_map.set_translation_key(
        "Unstretched length",
        HashMap::from([
            ("en", "Unstretched length"),
            ("zh", "自然长度"),
            ("de", "Ungedehnte Länge"),
            ("es", "Longitud sin estirar"),
            ("fr", "Longueur au repos"),
            ("ja", "自然長"),
            ("ko", "자연 길이"),
        ]),
    );
}
