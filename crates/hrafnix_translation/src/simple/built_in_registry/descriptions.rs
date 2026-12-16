//! Built-in component, parameter, and port descriptions use English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for built-in component, parameter, and port descriptions.
#[allow(clippy::too_many_lines)] // Flat catalog table; grows with the built-in component set.
pub(super) fn add_descriptions_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "A flexible geared shaft connecting two rotational mechanical attachment points.",
        HashMap::from([
            ("en", "A flexible geared shaft connecting two rotational mechanical attachment points."),
            ("zh", "连接两个旋转机械连接点的柔性齿轮轴。"),
            ("de", "Eine elastische Getriebewelle zwischen zwei rotatorischen mechanischen Befestigungspunkten."),
            ("es", "Un eje flexible con engranaje que conecta dos puntos de conexión mecánicos rotacionales."),
            ("fr", "Un arbre flexible à engrenages reliant deux points d'attache mécaniques rotatifs."),
            ("ja", "2つの回転機械接続点を結ぶ柔軟なギアシャフト。"),
            ("ko", "두 회전 기계 연결 지점을 연결하는 유연한 기어 축."),
        ]),
    );
    translation_map.set_translation_key(
        "A flexible shaft connecting two rotational mechanical attachment points.",
        HashMap::from([
            (
                "en",
                "A flexible shaft connecting two rotational mechanical attachment points.",
            ),
            ("zh", "连接两个旋转机械连接点的柔性轴。"),
            (
                "de",
                "Eine federnde Welle zwischen zwei rotationalen mechanischen Anschlusspunkten.",
            ),
            (
                "es",
                "Un eje flexible que conecta dos puntos de conexión mecánicos rotacionales.",
            ),
            (
                "fr",
                "Un arbre flexible reliant deux points de raccordement mécaniques en rotation.",
            ),
            ("ja", "2つの回転機械接続点をつなぐ柔軟軸。"),
            ("ko", "두 개의 회전 기계 연결점을 연결하는 탄성 축."),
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
        "A linear spring that becomes slack when its attachment points separate beyond the free length.",
        HashMap::from([
            ("en", "A linear spring that becomes slack when its attachment points separate beyond the free length."),
            ("zh", "当连接点间距超过自由长度时变为松弛的线性弹簧。"),
            ("de", "Eine lineare Feder, die spielerig wird, wenn ihre Anschlusspunkte weiter als die freie Länge auseinandergehen."),
            ("es", "Un resorte lineal que queda con holgura cuando sus puntos de conexión se separan más allá de la longitud libre."),
            ("fr", "Un ressort linéaire qui devient mou quand ses points de raccordement s'écartent au-delà de la longueur libre."),
            ("ja", "接続点が自由長を超えて離れると遊びになる線形ばね。"),
            ("ko", "연결점들이 자유 길이 이상으로 떨어지면 장력이 풀리는 선형 스프링."),
        ]),
    );
    translation_map.set_translation_key(
        "A rotational inertia coupled between two shafts with a configured gear ratio.",
        HashMap::from([
            ("en", "A rotational inertia coupled between two shafts with a configured gear ratio."),
            ("zh", "以配置传动比耦合在两根轴之间的转动惯量。"),
            ("de", "Eine Drehträgheit, die zwei Wellen mit einem konfigurierten Übersetzungsverhältnis koppelt."),
            ("es", "Una inercia rotacional acoplada entre dos ejes con una relación de transmisión configurada."),
            ("fr", "Une inertie rotative couplée entre deux arbres avec un rapport d'engrenage configuré."),
            ("ja", "設定されたギア比で2本の軸の間に結合された回転慣性。"),
            ("ko", "설정된 기어비로 두 축 사이에 결합된 회전 관성."),
        ]),
    );
    translation_map.set_translation_key(
        "A rotational inertia with multi-port rotational mechanical attachment points.",
        HashMap::from([
            (
                "en",
                "A rotational inertia with multi-port rotational mechanical attachment points.",
            ),
            ("zh", "具有多端口旋转机械连接点的转动惯量。"),
            ("de", "Eine Drehträgheit mit Mehrport-Befestigungspunkten."),
            (
                "es",
                "Una inercia rotacional con puntos de conexión mecánicos rotacionales multipuerto.",
            ),
            (
                "fr",
                "Une inertie rotative avec des points d'attache mécaniques rotatifs multiports.",
            ),
            ("ja", "マルチポート回転機械接続点を持つ回転慣性。"),
            ("ko", "다중 포트 회전 기계 연결 지점을 가진 회전 관성."),
        ]),
    );
    translation_map.set_translation_key(
        "A rotational inertia with static and kinetic Coulomb friction.",
        HashMap::from([
            (
                "en",
                "A rotational inertia with static and kinetic Coulomb friction.",
            ),
            ("zh", "具有静摩擦和动库仑摩擦的转动惯量。"),
            (
                "de",
                "Eine Drehträgheit mit Haft- und Gleit-Coulomb-Reibung.",
            ),
            (
                "es",
                "Una inercia rotacional con fricción de Coulomb estática y cinética.",
            ),
            (
                "fr",
                "Une inertie rotative avec frottement de Coulomb statique et cinétique.",
            ),
            ("ja", "静摩擦と動クーロン摩擦を持つ回転慣性。"),
            ("ko", "정지 및 운동 쿨롱 마찰을 가진 회전 관성."),
        ]),
    );
    translation_map.set_translation_key(
        "A rotational inertia with two rotational mechanical attachment points.",
        HashMap::from([
            (
                "en",
                "A rotational inertia with two rotational mechanical attachment points.",
            ),
            ("zh", "具有两个旋转机械连接点的转动惯量。"),
            (
                "de",
                "Ein Massenträgheitsmoment mit zwei rotationalen mechanischen Anschlusspunkten.",
            ),
            (
                "es",
                "Una inercia rotacional con dos puntos de conexión mecánicos rotacionales.",
            ),
            (
                "fr",
                "Une inertie rotative avec deux points de raccordement mécaniques en rotation.",
            ),
            ("ja", "2つの回転機械接続点を持つ回転慣性。"),
            ("ko", "두 개의 회전 기계 연결점을 가진 관성 모멘트."),
        ]),
    );
    translation_map.set_translation_key(
        "A stationary boundary for multiple translational mechanical connections.",
        HashMap::from([
            (
                "en",
                "A stationary boundary for multiple translational mechanical connections.",
            ),
            ("zh", "多个平动机械连接的静止边界。"),
            (
                "de",
                "Eine stationäre Grenze für mehrere translatorische mechanische Verbindungen.",
            ),
            (
                "es",
                "Un límite estacionario para múltiples conexiones mecánicas traslacionales.",
            ),
            (
                "fr",
                "Une limite stationnaire pour plusieurs connexions mécaniques de translation.",
            ),
            ("ja", "複数の並進機械接続のための固定境界。"),
            ("ko", "여러 병진 기계 연결을 위한 고정 경계."),
        ]),
    );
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
        "A stationary wall with a stop position and viscous friction.",
        HashMap::from([
            (
                "en",
                "A stationary wall with a stop position and viscous friction.",
            ),
            ("zh", "带停止位置和粘性摩擦的固定墙。"),
            (
                "de",
                "Eine ortsfeste Wand mit Anschlagposition und visuoser Reibung.",
            ),
            (
                "es",
                "Una pared fija con posición de tope y fricción viscosa.",
            ),
            (
                "fr",
                "Une paroi fixe avec position de butée et frottement visqueux.",
            ),
            ("ja", "ストップ位置と粘性摩擦を持つ固定ウォール。"),
            ("ko", "스톱 위치와 점성 마찰이 있는 고정 벽."),
        ]),
    );
    translation_map.set_translation_key(
        "A torsional spring connecting two rotational mechanical attachment points.",
        HashMap::from([
            (
                "en",
                "A torsional spring connecting two rotational mechanical attachment points.",
            ),
            ("zh", "连接两个旋转机械连接点的扭转弹簧。"),
            (
                "de",
                "Eine Torsionsfeder zwischen zwei rotationalen mechanischen Anschlusspunkten.",
            ),
            (
                "es",
                "Un resorte de torsión que conecta dos puntos de conexión mecánicos rotacionales.",
            ),
            (
                "fr",
                "Un ressort de torsion reliant deux points de raccordement mécaniques en rotation.",
            ),
            ("ja", "2つの回転機械接続点をつなぐねじりばね。"),
            ("ko", "두 개의 회전 기계 연결점을 연결하는 비틀림 스프링."),
        ]),
    );
    translation_map.set_translation_key(
        "A translating mass coupled through a lever with two configured arm lengths.",
        HashMap::from([
            ("en", "A translating mass coupled through a lever with two configured arm lengths."),
            ("zh", "通过具有两个配置臂长的杠杆耦合的平动质量块。"),
            ("de", "Eine translatorische Masse, gekoppelt über einen Hebel mit zwei konfigurierten Armlängen."),
            ("es", "Una masa traslacional acoplada mediante una palanca con dos longitudes de brazo configuradas."),
            ("fr", "Une masse en translation couplée par un levier à deux longueurs de bras configurées."),
            ("ja", "設定された2つの腕の長さを持つレバーで結合された並進質量。"),
            ("ko", "설정된 두 팔 길이를 가진 레버로 결합된 병진 질량."),
        ]),
    );
    translation_map.set_translation_key(
        "A translating mass with multi-port mechanical attachment points.",
        HashMap::from([
            (
                "en",
                "A translating mass with multi-port mechanical attachment points.",
            ),
            ("zh", "具有多端口机械连接点的平动质量块。"),
            (
                "de",
                "Eine translatorische Masse mit Mehrport-Befestigungspunkten.",
            ),
            (
                "es",
                "Una masa traslacional con puntos de conexión mecánicos multipuerto.",
            ),
            (
                "fr",
                "Une masse en translation avec des points d'attache mécaniques multiports.",
            ),
            ("ja", "マルチポート機械接続点を持つ並進質量。"),
            ("ko", "다중 포트 기계 연결 지점을 가진 병진 질량."),
        ]),
    );
    translation_map.set_translation_key(
        "A translating mass with static and kinetic Coulomb friction.",
        HashMap::from([
            (
                "en",
                "A translating mass with static and kinetic Coulomb friction.",
            ),
            ("zh", "具有静摩擦和动库仑摩擦的平动质量块。"),
            (
                "de",
                "Eine translatorische Masse mit Haft- und Gleit-Coulomb-Reibung.",
            ),
            (
                "es",
                "Una masa traslacional con fricción de Coulomb estática y cinética.",
            ),
            (
                "fr",
                "Une masse en translation avec frottement de Coulomb statique et cinétique.",
            ),
            ("ja", "静摩擦と動クーロン摩擦を持つ並進質量。"),
            ("ko", "정지 및 운동 쿨롱 마찰을 가진 병진 질량."),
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
        "Angle",
        HashMap::from([
            ("en", "Angle"),
            ("zh", "角度"),
            ("de", "Winkel"),
            ("es", "Ángulo"),
            ("fr", "Angle"),
            ("ja", "角度"),
            ("ko", "각도"),
        ]),
    );
    translation_map.set_translation_key(
        "Angular velocity",
        HashMap::from([
            ("en", "Angular velocity"),
            ("zh", "角速度"),
            ("de", "Winkelgeschwindigkeit"),
            ("es", "Velocidad angular"),
            ("fr", "Vitesse angulaire"),
            ("ja", "角速度"),
            ("ko", "각속도"),
        ]),
    );
    translation_map.set_translation_key(
        "Applies a configured force to a translational mechanical attachment point.",
        HashMap::from([
            ("en", "Applies a configured force to a translational mechanical attachment point."),
            ("zh", "将配置的力施加到平移机械连接点。"),
            ("de", "Wendet eine konfigurierte Kraft auf einen translatorischen mechanischen Anschlusspunkt an."),
            ("es", "Aplica una fuerza configurada a un punto de conexión mecánico de traslación."),
            ("fr", "Applique une force configurée à un point de raccordement mécanique en translation."),
            ("ja", "設定された力を並進機械接続点に施加します。"),
            ("ko", "설정된 힘을 병진 기계 연결점에 가합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Applies a configured torque to a rotational mechanical attachment point.",
        HashMap::from([
            ("en", "Applies a configured torque to a rotational mechanical attachment point."),
            ("zh", "向旋转机械连接点施加配置的扭矩。"),
            ("de", "Bringt ein konfiguriertes Drehmoment auf einen rotatorischen mechanischen Befestigungspunkt auf."),
            ("es", "Aplica un par configurado a un punto de conexión mecánico rotacional."),
            ("fr", "Applique un couple configuré à un point d'attache mécanique rotatif."),
            ("ja", "回転機械接続点に設定されたトルクを加えます。"),
            ("ko", "회전 기계 연결 지점에 설정된 토크를 가합니다."),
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
        "Connects two translational mechanical attachment points without adding dynamics.",
        HashMap::from([
            ("en", "Connects two translational mechanical attachment points without adding dynamics."),
            ("zh", "在不增加动力学的情况下连接两个平动机械连接点。"),
            ("de", "Verbindet zwei translatorische mechanische Befestigungspunkte ohne zusätzliche Dynamik."),
            ("es", "Conecta dos puntos de conexión mecánicos traslacionales sin añadir dinámica."),
            ("fr", "Connecte deux points d'attache mécaniques de translation sans ajouter de dynamique."),
            ("ja", "動特性を追加せずに2つの並進機械接続点を接続します。"),
            ("ko", "동역학을 추가하지 않고 두 병진 기계 연결 지점을 연결합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Controls a rotational mechanical attachment point to follow a speed reference with an internal PID controller.",
        HashMap::from([
            ("en", "Controls a rotational mechanical attachment point to follow a speed reference with an internal PID controller."),
            ("zh", "通过内部PID控制器控制旋转机械连接点跟随速度参考。"),
            ("de", "Steuert einen rotationalen mechanischen Anschlusspunkt mit einem internen PID-Regler einem Drehzahl-Sollwert folgend."),
            ("es", "Controla un punto de conexión mecánico rotacional para que siga una referencia de velocidad con un controlador PID interno."),
            ("fr", "Commande un point de raccordement mécanique en rotation pour qu'il suive une consigne de vitesse avec un régulateur PID interne."),
            ("ja", "内部PID控制器で回転機械接続点を速度指令に追従させます。"),
            ("ko", "내장 PID 제어기로 회전 기계 연결점이 속도 지령을 따르도록 제어합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Converts between translational and rotational motion with a ball screw.",
        HashMap::from([
            ("en", "Converts between translational and rotational motion with a ball screw."),
            ("zh", "通过滚珠丝杠在平移运动和旋转运动之间转换。"),
            ("de", "Wandelt mit einer Kugelumlaufspindel zwischen translatorischer und rotationaler Bewegung um."),
            ("es", "Convierte entre movimiento de traslación y rotacional con un husillo de bolas."),
            ("fr", "Convertit entre mouvement de translation et de rotation avec un sillet à billes."),
            ("ja", "ボールねじで並進運動と回転運動を変換します。"),
            ("ko", "볼 스크루로 병진 운동과 회전 운동을 변환합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Converts between translational and rotational motion with a rack and pinion.",
        HashMap::from([
            ("en", "Converts between translational and rotational motion with a rack and pinion."),
            ("zh", "通过齿轮齿条在平移运动和旋转运动之间转换。"),
            ("de", "Wandelt mit einer Zahnstange und einem Ritzel zwischen translatorischer und rotationaler Bewegung um."),
            ("es", "Convierte entre movimiento de traslación y rotacional con una cremallera y un piñón."),
            ("fr", "Convertit entre mouvement de translation et de rotation avec une crémaillère et un pignon."),
            ("ja", "ラックピニオンで並進運動と回転運動を変換します。"),
            ("ko", "랙 앤 피니언으로 병진 운동과 회전 운동을 변환합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Couples two rotational mechanical attachment points through a geared friction clutch.",
        HashMap::from([
            ("en", "Couples two rotational mechanical attachment points through a geared friction clutch."),
            ("zh", "通过齿轮摩擦离合器连接两个旋转机械连接点。"),
            ("de", "Koppelt zwei rotatorische mechanische Befestigungspunkte über eine verzahnte Reibungskupplung."),
            ("es", "Acopla dos puntos de conexión mecánicos rotacionales mediante un embrague de fricción con engranaje."),
            ("fr", "Couple deux points d'attache mécaniques rotatifs via un embrayage à friction à engrenages."),
            ("ja", "ギア付き摩擦クラッチを介して2つの回転機械接続点を結合します。"),
            ("ko", "기어 마찰 클러치를 통해 두 회전 기계 연결 지점을 결합합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Couples two rotational mechanical attachment points through a worm gear drive.",
        HashMap::from([
            ("en", "Couples two rotational mechanical attachment points through a worm gear drive."),
            ("zh", "通过蜗轮蜗杆传动连接两个旋转机械连接点。"),
            ("de", "Koppelt zwei rotatorische mechanische Befestigungspunkte über ein Schneckengetriebe."),
            ("es", "Acopla dos puntos de conexión mecánicos rotacionales mediante un tornillo sin fin."),
            ("fr", "Couple deux points d'attache mécaniques rotatifs par une transmission à vis sans fin."),
            ("ja", "ウォームギア駆動を介して2つの回転機械接続点を結合します。"),
            ("ko", "웜 기어 구동을 통해 두 회전 기계 연결 지점을 결합합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Couples two translational mechanical attachment points through a pulley with viscous friction.",
        HashMap::from([
            ("en", "Couples two translational mechanical attachment points through a pulley with viscous friction."),
            ("zh", "通过带粘性摩擦的滑轮耦合两个平移机械连接点。"),
            ("de", "Koppelt zwei translatorische mechanische Anschlusspunkte über eine Umlenkrolle mit visuoser Reibung."),
            ("es", "Acopla dos puntos de conexión mecánicos de traslación mediante una polea con fricción viscosa."),
            ("fr", "Couple deux points de raccordement mécaniques en translation via une poulie avec frottement visqueux."),
            ("ja", "粘性摩擦付きプーリーを介して2つの並進機械接続点を結合します。"),
            ("ko", "점성 마찰이 있는 풀리를 통해 두 병진 기계 연결점을 결합합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Derivative gain",
        HashMap::from([
            ("en", "Derivative gain"),
            ("zh", "微分增益"),
            ("de", "Differentialverstärkung"),
            ("es", "Ganancia derivativa"),
            ("fr", "Gain dérivé"),
            ("ja", "微分ゲイン"),
            ("ko", "미분 이득"),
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
        "Force",
        HashMap::from([
            ("en", "Force"),
            ("zh", "力"),
            ("de", "Kraft"),
            ("es", "Fuerza"),
            ("fr", "Force"),
            ("ja", "力"),
            ("ko", "힘"),
        ]),
    );
    translation_map.set_translation_key(
        "Friction speed",
        HashMap::from([
            ("en", "Friction speed"),
            ("zh", "摩擦速度"),
            ("de", "Reibungsgeschwindigkeit"),
            ("es", "Velocidad de fricción"),
            ("fr", "Vitesse de frottement"),
            ("ja", "摩擦速度"),
            ("ko", "마찰 속도"),
        ]),
    );
    translation_map.set_translation_key(
        "Gear friction coefficient",
        HashMap::from([
            ("en", "Gear friction coefficient"),
            ("zh", "齿轮摩擦系数"),
            ("de", "Getriebereibungskoeffizient"),
            ("es", "Coeficiente de fricción del engranaje"),
            ("fr", "Coefficient de frottement d'engrenage"),
            ("ja", "ギア摩擦係数"),
            ("ko", "기어 마찰 계수"),
        ]),
    );
    translation_map.set_translation_key(
        "Gear ratio",
        HashMap::from([
            ("en", "Gear ratio"),
            ("zh", "齿轮比"),
            ("de", "Übersetzung"),
            ("es", "Relación de engranaje"),
            ("fr", "Rapport de transmission"),
            ("ja", "ギア比"),
            ("ko", "기어비"),
        ]),
    );
    translation_map.set_translation_key(
        "Imposes a configured angle and angular velocity on a rotational mechanical attachment point.",
        HashMap::from([
            ("en", "Imposes a configured angle and angular velocity on a rotational mechanical attachment point."),
            ("zh", "对旋转机械连接点施加配置的角度和角速度。"),
            ("de", "Erzwingt einen konfigurierten Winkel und eine konfigurierte Winkelgeschwindigkeit an einem rotationalen mechanischen Anschlusspunkt."),
            ("es", "Impone un ángulo y una velocidad angular configurados a un punto de conexión mecánico rotacional."),
            ("fr", "Impose un angle et une vitesse angulaire configurés à un point de raccordement mécanique en rotation."),
            ("ja", "設定された角度と角速度を回転機械接続点に強制します。"),
            ("ko", "설정된 각도와 각속도를 회전 기계 연결점에 강제합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Imposes a configured angular velocity on a rotational mechanical attachment point.",
        HashMap::from([
            ("en", "Imposes a configured angular velocity on a rotational mechanical attachment point."),
            ("zh", "对旋转机械连接点施加配置的角速度。"),
            ("de", "Erzwingt eine konfigurierte Winkelgeschwindigkeit an einem rotationalen mechanischen Anschlusspunkt."),
            ("es", "Impone una velocidad angular configurada a un punto de conexión mecánico rotacional."),
            ("fr", "Impose une vitesse angulaire configurée à un point de raccordement mécanique en rotation."),
            ("ja", "設定された角速度を回転機械接続点に強制します。"),
            ("ko", "설정된 각속도를 회전 기계 연결점에 강제합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Imposes a configured velocity on a translational mechanical attachment point.",
        HashMap::from([
            ("en", "Imposes a configured velocity on a translational mechanical attachment point."),
            ("zh", "对平移机械连接点施加配置的速度。"),
            ("de", "Erzwingt eine konfigurierte Geschwindigkeit an einem translatorischen mechanischen Anschlusspunkt."),
            ("es", "Impone una velocidad configurada a un punto de conexión mecánico de traslación."),
            ("fr", "Impose une vitesse configurée à un point de raccordement mécanique en translation."),
            ("ja", "設定された速度を並進機械接続点に強制します。"),
            ("ko", "설정된 속도를 병진 기계 연결점에 강제합니다."),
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
        "Integral gain",
        HashMap::from([
            ("en", "Integral gain"),
            ("zh", "积分增益"),
            ("de", "Integrationsverstärkung"),
            ("es", "Ganancia integral"),
            ("fr", "Gain intégral"),
            ("ja", "積分ゲイン"),
            ("ko", "적분 이득"),
        ]),
    );
    translation_map.set_translation_key(
        "Kinetic friction",
        HashMap::from([
            ("en", "Kinetic friction"),
            ("zh", "动摩擦"),
            ("de", "Gleitreibung"),
            ("es", "Fricción cinética"),
            ("fr", "Frottement cinétique"),
            ("ja", "動摩擦"),
            ("ko", "운동 마찰"),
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
        "Lever arm 1",
        HashMap::from([
            ("en", "Lever arm 1"),
            ("zh", "杠杆臂 1"),
            ("de", "Hebelarm 1"),
            ("es", "Brazo de palanca 1"),
            ("fr", "Bras de levier 1"),
            ("ja", "レバーアーム 1"),
            ("ko", "레버 암 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Lever arm 2",
        HashMap::from([
            ("en", "Lever arm 2"),
            ("zh", "杠杆臂 2"),
            ("de", "Hebelarm 2"),
            ("es", "Brazo de palanca 2"),
            ("fr", "Bras de levier 2"),
            ("ja", "レバーアーム 2"),
            ("ko", "레버 암 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum angle",
        HashMap::from([
            ("en", "Maximum angle"),
            ("zh", "最大角度"),
            ("de", "Maximaler Winkel"),
            ("es", "Ángulo máximo"),
            ("fr", "Angle maximal"),
            ("ja", "最大角度"),
            ("ko", "최대 각도"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum position",
        HashMap::from([
            ("en", "Maximum position"),
            ("zh", "最大位置"),
            ("de", "Maximale Position"),
            ("es", "Posición máxima"),
            ("fr", "Position maximale"),
            ("ja", "最大位置"),
            ("ko", "최대 위치"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum torque",
        HashMap::from([
            ("en", "Maximum torque"),
            ("zh", "最大扭矩"),
            ("de", "Maximales Drehmoment"),
            ("es", "Par máximo"),
            ("fr", "Couple maximal"),
            ("ja", "最大トルク"),
            ("ko", "최대 토크"),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the angle of a rotational mechanical attachment point.",
        HashMap::from([
            (
                "en",
                "Measures the angle of a rotational mechanical attachment point.",
            ),
            ("zh", "测量旋转机械连接点的角度。"),
            (
                "de",
                "Miss den Winkel eines rotationalen mechanischen Anschlusspunkts.",
            ),
            (
                "es",
                "Mide el ángulo de un punto de conexión mecánico rotacional.",
            ),
            (
                "fr",
                "Mesure l'angle d'un point de raccordement mécanique en rotation.",
            ),
            ("ja", "回転機械接続点の角度を測定します。"),
            ("ko", "회전 기계 연결점의 각도를 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the angular velocity of a rotational mechanical attachment point.",
        HashMap::from([
            (
                "en",
                "Measures the angular velocity of a rotational mechanical attachment point.",
            ),
            ("zh", "测量旋转机械连接点的角速度。"),
            (
                "de",
                "Miss die Winkelgeschwindigkeit eines rotationalen mechanischen Anschlusspunkts.",
            ),
            (
                "es",
                "Mide la velocidad angular de un punto de conexión mecánico rotacional.",
            ),
            (
                "fr",
                "Mesure la vitesse angulaire d'un point de raccordement mécanique en rotation.",
            ),
            ("ja", "回転機械接続点の角速度を測定します。"),
            ("ko", "회전 기계 연결점의 각속도를 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the force at a translational mechanical attachment point.",
        HashMap::from([
            (
                "en",
                "Measures the force at a translational mechanical attachment point.",
            ),
            ("zh", "测量平移机械连接点处的力。"),
            (
                "de",
                "Miss die Kraft an einem translatorischen mechanischen Anschlusspunkt.",
            ),
            (
                "es",
                "Mide la fuerza en un punto de conexión mecánico de traslación.",
            ),
            (
                "fr",
                "Mesure la force en un point de raccordement mécanique en translation.",
            ),
            ("ja", "並進機械接続点の力を測定します。"),
            ("ko", "병진 기계 연결점의 힘을 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the position of a translational mechanical attachment point.",
        HashMap::from([
            (
                "en",
                "Measures the position of a translational mechanical attachment point.",
            ),
            ("zh", "测量平移机械连接点的位置。"),
            (
                "de",
                "Miss die Position eines translatorischen mechanischen Anschlusspunkts.",
            ),
            (
                "es",
                "Mide la posición de un punto de conexión mecánico de traslación.",
            ),
            (
                "fr",
                "Mesure la position d'un point de raccordement mécanique en translation.",
            ),
            ("ja", "並進機械接続点の位置を測定します。"),
            ("ko", "병진 기계 연결점의 위치를 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the torque at a rotational mechanical attachment point.",
        HashMap::from([
            (
                "en",
                "Measures the torque at a rotational mechanical attachment point.",
            ),
            ("zh", "测量旋转机械连接点处的扭矩。"),
            (
                "de",
                "Miss das Drehmoment an einem rotationalen mechanischen Anschlusspunkt.",
            ),
            (
                "es",
                "Mide el par en un punto de conexión mecánico rotacional.",
            ),
            (
                "fr",
                "Mesure le couple en un point de raccordement mécanique en rotation.",
            ),
            ("ja", "回転機械接続点のトルクを測定します。"),
            ("ko", "회전 기계 연결점의 토크를 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the velocity of a translational mechanical attachment point.",
        HashMap::from([
            (
                "en",
                "Measures the velocity of a translational mechanical attachment point.",
            ),
            ("zh", "测量平移机械连接点的速度。"),
            (
                "de",
                "Miss die Geschwindigkeit eines translatorischen mechanischen Anschlusspunkts.",
            ),
            (
                "es",
                "Mide la velocidad de un punto de conexión mecánico de traslación.",
            ),
            (
                "fr",
                "Mesure la vitesse d'un point de raccordement mécanique en translation.",
            ),
            ("ja", "並進機械接続点の速度を測定します。"),
            ("ko", "병진 기계 연결점의 속도를 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Minimum angle",
        HashMap::from([
            ("en", "Minimum angle"),
            ("zh", "最小角度"),
            ("de", "Minimaler Winkel"),
            ("es", "Ángulo mínimo"),
            ("fr", "Angle minimal"),
            ("ja", "最小角度"),
            ("ko", "최소 각도"),
        ]),
    );
    translation_map.set_translation_key(
        "Minimum position",
        HashMap::from([
            ("en", "Minimum position"),
            ("zh", "最小位置"),
            ("de", "Minimale Position"),
            ("es", "Posición mínima"),
            ("fr", "Position minimale"),
            ("ja", "最小位置"),
            ("ko", "최소 위치"),
        ]),
    );
    translation_map.set_translation_key(
        "Moment of inertia",
        HashMap::from([
            ("en", "Moment of inertia"),
            ("zh", "转动惯量"),
            ("de", "Massenträgheit"),
            ("es", "Momento de inercia"),
            ("fr", "Moment d'inertie"),
            ("ja", "慣性モーメント"),
            ("ko", "관성 모멘트"),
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
        "Numerical damping",
        HashMap::from([
            ("en", "Numerical damping"),
            ("zh", "数值阻尼"),
            ("de", "Numerische Dämpfung"),
            ("es", "Amortiguación numérica"),
            ("fr", "Amortissement numérique"),
            ("ja", "数値減衰"),
            ("ko", "수치 감쇠"),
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
        "Position",
        HashMap::from([
            ("en", "Position"),
            ("zh", "位置"),
            ("de", "Position"),
            ("es", "Posición"),
            ("fr", "Position"),
            ("ja", "位置"),
            ("ko", "위치"),
        ]),
    );
    translation_map.set_translation_key(
        "Proportional gain",
        HashMap::from([
            ("en", "Proportional gain"),
            ("zh", "比例增益"),
            ("de", "Proportionalverstärkung"),
            ("es", "Ganancia proporcional"),
            ("fr", "Gain proportionnel"),
            ("ja", "比例ゲイン"),
            ("ko", "비례 이득"),
        ]),
    );
    translation_map.set_translation_key(
        "Reverse efficiency",
        HashMap::from([
            ("en", "Reverse efficiency"),
            ("zh", "反向效率"),
            ("de", "Rückwärtswirkungsgrad"),
            ("es", "Eficiencia inversa"),
            ("fr", "Rendement inverse"),
            ("ja", "逆転効率"),
            ("ko", "역방향 효율"),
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
        "Screw efficiency",
        HashMap::from([
            ("en", "Screw efficiency"),
            ("zh", "丝杠效率"),
            ("de", "Wirkungsgrad der Spindel"),
            ("es", "Eficiencia del husillo"),
            ("fr", "Rendement de la vis"),
            ("ja", "ねじ効率"),
            ("ko", "나사 효율"),
        ]),
    );
    translation_map.set_translation_key(
        "Screw lead",
        HashMap::from([
            ("en", "Screw lead"),
            ("zh", "导程"),
            ("de", "Spindelsteigung"),
            ("es", "Paso del husillo"),
            ("fr", "Pas de vis"),
            ("ja", "ねじリード"),
            ("ko", "나사 리드"),
        ]),
    );
    translation_map.set_translation_key(
        "Speed reference",
        HashMap::from([
            ("en", "Speed reference"),
            ("zh", "速度参考"),
            ("de", "Sollwert"),
            ("es", "Referencia de velocidad"),
            ("fr", "Consigne de vitesse"),
            ("ja", "速度指令"),
            ("ko", "속도 지령"),
        ]),
    );
    translation_map.set_translation_key(
        "Static friction",
        HashMap::from([
            ("en", "Static friction"),
            ("zh", "静摩擦"),
            ("de", "Haftreibung"),
            ("es", "Fricción estática"),
            ("fr", "Frottement statique"),
            ("ja", "静摩擦"),
            ("ko", "정마찰"),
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
        "Stop position",
        HashMap::from([
            ("en", "Stop position"),
            ("zh", "停止位置"),
            ("de", "Anschlagposition"),
            ("es", "Posición de tope"),
            ("fr", "Position de butée"),
            ("ja", "ストップ位置"),
            ("ko", "스톱 위치"),
        ]),
    );
    translation_map.set_translation_key(
        "Torque",
        HashMap::from([
            ("en", "Torque"),
            ("zh", "扭矩"),
            ("de", "Drehmoment"),
            ("es", "Par"),
            ("fr", "Couple"),
            ("ja", "トルク"),
            ("ko", "토크"),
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
    translation_map.set_translation_key(
        "Velocity",
        HashMap::from([
            ("en", "Velocity"),
            ("zh", "速度"),
            ("de", "Geschwindigkeit"),
            ("es", "Velocidad"),
            ("fr", "Vitesse"),
            ("ja", "速度"),
            ("ko", "속도"),
        ]),
    );
    translation_map.set_translation_key(
        "Viscous friction",
        HashMap::from([
            ("en", "Viscous friction"),
            ("zh", "粘性摩擦"),
            ("de", "Viskose Reibung"),
            ("es", "Fricción viscosa"),
            ("fr", "Frottement visqueux"),
            ("ja", "粘性摩擦"),
            ("ko", "점성 마찰"),
        ]),
    );
}
