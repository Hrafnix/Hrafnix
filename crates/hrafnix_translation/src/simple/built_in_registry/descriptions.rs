//! Built-in component, parameter, and port descriptions use English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for built-in component, parameter, and port descriptions.
#[allow(clippy::too_many_lines)] // Flat catalog table; grows with the built-in component set.
pub(super) fn add_descriptions_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "A battery with nominal voltage, capacity, and state-of-charge reporting.",
        HashMap::from([
            (
                "en",
                "A battery with nominal voltage, capacity, and state-of-charge reporting.",
            ),
            ("zh", "具有标称电压、容量和荷电状态报告的电池。"),
            (
                "de",
                "Eine Batterie mit Nennspannung, Kapazität und Ladezustandsberichterstattung.",
            ),
            (
                "es",
                "Una batería con tensión nominal, capacidad e informe de estado de carga.",
            ),
            (
                "fr",
                "Une batterie avec tension nominale, capacité et rapport d'état de charge.",
            ),
            ("ja", "公称電圧、容量、充電状態報告を持つ電池。"),
            ("ko", "정격 전압, 용량, 충전 상태 보고를 가진 배터리."),
        ]),
    );
    translation_map.set_translation_key(
        "A capacitor with configured capacitance and numerical damping.",
        HashMap::from([
            (
                "en",
                "A capacitor with configured capacitance and numerical damping.",
            ),
            ("zh", "具有配置电容和数值阻尼的电容。"),
            (
                "de",
                "Ein Kondensator mit konfigurierter Kapazität und numerischer Dämpfung.",
            ),
            (
                "es",
                "Un condensador con capacitancia configurada y amortiguación numérica.",
            ),
            (
                "fr",
                "Un condensateur avec capacité configurée et amortissement numérique.",
            ),
            ("ja", "設定された電気容量と数値減衰を持つコンデンサ。"),
            ("ko", "설정된 정전용량과 수치 감쇠를 가진 콘덴서."),
        ]),
    );
    translation_map.set_translation_key(
        "A JK latch with set and reset inputs and complementary outputs.",
        HashMap::from([
            (
                "en",
                "A JK latch with set and reset inputs and complementary outputs.",
            ),
            ("zh", "具有置位和复位输入及互补输出的 JK 锁存器。"),
            (
                "de",
                "Ein JK-Latch mit Setz- und Rücksetzeingängen sowie komplementären Ausgängen.",
            ),
            (
                "es",
                "Un biestable JK con entradas de activación y reinicio y salidas complementarias.",
            ),
            (
                "fr",
                "Une bascule JK avec entrées de mise à un et de remise à zéro et sorties complémentaires.",
            ),
            ("ja", "セット入力とリセット入力、および相補出力を持つJKラッチ。"),
            ("ko", "설정 및 재설정 입력과 상보 출력을 갖는 JK 래치."),
        ]),
    );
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
        "A multi-port capacitor with configured capacitance and numerical damping.",
        HashMap::from([
            (
                "en",
                "A multi-port capacitor with configured capacitance and numerical damping.",
            ),
            ("zh", "具有配置电容和数值阻尼的多端口电容。"),
            (
                "de",
                "Ein Mehrport-Kondensator mit konfigurierter Kapazität und numerischer Dämpfung.",
            ),
            (
                "es",
                "Un condensador multipuerto con capacitancia configurada y amortiguación numérica.",
            ),
            (
                "fr",
                "Un condensateur multiport avec capacité configurée et amortissement numérique.",
            ),
            (
                "ja",
                "設定された電気容量と数値減衰を持つマルチポートコンデンサ。",
            ),
            ("ko", "설정된 정전용량과 수치 감쇠를 가진 다중 포트 콘덴서."),
        ]),
    );
    translation_map.set_translation_key(
        "A proportional-integral controller with a lead compensator.",
        HashMap::from([
            (
                "en",
                "A proportional-integral controller with a lead compensator.",
            ),
            ("zh", "带超前补偿器的比例-积分控制器。"),
            (
                "de",
                "Ein Proportional-Integral-Regler mit Vorhaltkompensator.",
            ),
            (
                "es",
                "Un controlador proporcional-integral con compensador de adelanto.",
            ),
            (
                "fr",
                "Un régulateur proportionnel-intégral avec compensateur à avance de phase.",
            ),
            ("ja", "進み補償器を備えた比例積分制御器。"),
            ("ko", "리드 보상기를 갖춘 비례-적분 제어기."),
        ]),
    );
    translation_map.set_translation_key(
        "A resistor whose conductance is controlled by a scalar input signal.",
        HashMap::from([
            ("en", "A resistor whose conductance is controlled by a scalar input signal."),
            ("zh", "电导由标量输入信号控制的电阻。"),
            ("de", "Ein Widerstand, dessen Leitwert durch ein skalares Eingangssignal gesteuert wird."),
            ("es", "Una resistencia cuya conductancia está controlada por una señal de entrada escalar."),
            ("fr", "Une résistance dont la conductance est commandée par un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号でコンダクタンスを制御する抵抗。"),
            ("ko", "스칼라 입력 신호로 컨덕턴스가 제어되는 저항."),
        ]),
    );
    translation_map.set_translation_key(
        "A resistor with configured conductance.",
        HashMap::from([
            ("en", "A resistor with configured conductance."),
            ("zh", "具有配置电导的电阻。"),
            ("de", "Ein Widerstand mit konfigurierter Leitfähigkeit."),
            ("es", "Una resistencia con conductancia configurada."),
            ("fr", "Une résistance avec conductance configurée."),
            ("ja", "設定されたコンダクタンスを持つ抵抗。"),
            ("ko", "설정된 컨덕턴스를 가진 저항."),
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
        "A set-reset flip-flop latch operating on scalar logic inputs.",
        HashMap::from([
            (
                "en",
                "A set-reset flip-flop latch operating on scalar logic inputs.",
            ),
            ("zh", "作用于标量逻辑输入的置位-复位触发锁存器。"),
            ("de", "Ein Set-Reset-Flipflop für skalare Logikeingänge."),
            (
                "es",
                "Un biestable set-reset que opera con entradas lógicas escalares.",
            ),
            (
                "fr",
                "Une bascule set-reset fonctionnant sur des entrées logiques scalaires.",
            ),
            ("ja", "スカラー論理入力で動作するセット・リセットラッチ。"),
            ("ko", "스칼라 논리 입력으로 동작하는 셋-리셋 래치."),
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
        "Actual value",
        HashMap::from([
            ("en", "Actual value"),
            ("zh", "实际值"),
            ("de", "Istwert"),
            ("es", "Valor actual"),
            ("fr", "Valeur réelle"),
            ("ja", "実測値"),
            ("ko", "실측값"),
        ]),
    );
    translation_map.set_translation_key(
        "Adds two scalar input signals.",
        HashMap::from([
            ("en", "Adds two scalar input signals."),
            ("zh", "将两个标量输入信号相加。"),
            ("de", "Addiert zwei skalare Eingangssignale."),
            ("es", "Suma dos señales de entrada escalares."),
            ("fr", "Additionne deux signaux d'entrée scalaires."),
            ("ja", "2つのスカラー入力信号を加算します。"),
            ("ko", "두 개의 스칼라 입력 신호를 더합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Adds zero-mean random noise to a scalar input signal.",
        HashMap::from([
            (
                "en",
                "Adds zero-mean random noise to a scalar input signal.",
            ),
            ("zh", "向标量输入信号添加零均值随机噪声。"),
            (
                "de",
                "Addiert mittelwertfreies Zufallsrauschen zu einem skalaren Eingangssignal.",
            ),
            (
                "es",
                "Añade ruido aleatorio de media cero a una señal de entrada escalar.",
            ),
            (
                "fr",
                "Ajoute un bruit aléatoire de moyenne nulle à un signal d'entrée scalaire.",
            ),
            (
                "ja",
                "スカラー入力信号に平均0のランダムノイズを加算します。",
            ),
            ("ko", "스칼라 입력 신호에 평균 0의 무작위 잡음을 더합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Amplitude",
        HashMap::from([
            ("en", "Amplitude"),
            ("zh", "幅值"),
            ("de", "Amplitude"),
            ("es", "Amplitud"),
            ("fr", "Amplitude"),
            ("ja", "振幅"),
            ("ko", "진폭"),
        ]),
    );
    translation_map.set_translation_key(
        "An AC machine converting between electric and rotational mechanical power.",
        HashMap::from([
            ("en", "An AC machine converting between electric and rotational mechanical power."),
            ("zh", "在电能和旋转机械功率之间转换的交流电机。"),
            ("de", "Eine Drehstrommaschine, die zwischen elektrischer und rotatorischer mechanischer Leistung umwandelt."),
            ("es", "Una máquina de CA que convierte entre potencia eléctrica y potencia mecánica rotacional."),
            ("fr", "Une machine à courant alternatif convertissant entre puissance électrique et puissance mécanique rotative."),
            ("ja", "電気動力と回転動力を変換する交流機。"),
            ("ko", "전기 동력과 회전 동력을 변환하는 교류 전동기."),
        ]),
    );
    translation_map.set_translation_key(
        "An electric motor converting electric power to rotational mechanical power.",
        HashMap::from([
            ("en", "An electric motor converting electric power to rotational mechanical power."),
            ("zh", "将电能转换为旋转机械功率的电动机。"),
            ("de", "Ein Elektromotor, der elektrische Leistung in rotatorische mechanische Leistung umwandelt."),
            ("es", "Un motor eléctrico que convierte la potencia eléctrica en potencia mecánica rotacional."),
            ("fr", "Un moteur électrique convertissant la puissance électrique en puissance mécanique rotative."),
            ("ja", "電気を回転動力に変換する電気モータ。"),
            ("ko", "전기를 회전 동력으로 변환하는 전기 모터."),
        ]),
    );
    translation_map.set_translation_key(
        "An electric motor with an integrated gearbox converting electric power to rotational mechanical power.",
        HashMap::from([
            ("en", "An electric motor with an integrated gearbox converting electric power to rotational mechanical power."),
            ("zh", "带集成齿轮箱的电动机，将电能转换为旋转机械能。"),
            ("de", "Ein Elektromotor mit integriertem Getriebe, der elektrische Leistung in rotatorische mechanische Leistung umwandelt."),
            ("es", "Un motor eléctrico con caja de engranajes integrada que convierte potencia eléctrica en potencia mecánica rotacional."),
            ("fr", "Un moteur électrique avec réducteur intégré convertissant la puissance électrique en puissance mécanique rotative."),
            ("ja", "電気動力を回転動力に変換するギアボックス一体型電動モータ。"),
            ("ko", "전력을 회전 기계 동력으로 변환하는 기어박스 일체형 전기 모터."),
        ]),
    );
    translation_map.set_translation_key(
        "An inductor with configured inductance.",
        HashMap::from([
            ("en", "An inductor with configured inductance."),
            ("zh", "具有配置电感的电感。"),
            ("de", "Eine Spule mit konfigurierter Induktivität."),
            ("es", "Un inductor con inductancia configurada."),
            ("fr", "Une bobine avec une inductance configurée."),
            ("ja", "設定されたインダクタンスを持つインダクタ。"),
            ("ko", "설정된 인덕턴스를 가진 인덕터."),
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
        "Applies hysteresis switching between configured lower and upper thresholds.",
        HashMap::from([
            ("en", "Applies hysteresis switching between configured lower and upper thresholds."),
            ("zh", "在配置的上下阈值之间应用滞环切换。"),
            ("de", "Wendet Hystereseschaltung zwischen konfiguriertem unterem und oberem Schwellenwert an."),
            ("es", "Aplica conmutación con histéresis entre los umbrales inferior y superior configurados."),
            ("fr", "Applique une commutation à hystérésis entre les seuils inférieur et supérieur configurés."),
            ("ja", "設定された下限・上限しきい値間でヒステリシス切替を行います。"),
            ("ko", "설정된 하한 및 상한 임계값 사이에서 히스테리시스 스위칭을 적용합니다."),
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
        "Base value",
        HashMap::from([
            ("en", "Base value"),
            ("zh", "基准值"),
            ("de", "Grundwert"),
            ("es", "Valor base"),
            ("fr", "Valeur de base"),
            ("ja", "基準値"),
            ("ko", "기준값"),
        ]),
    );
    translation_map.set_translation_key(
        "Battery voltage",
        HashMap::from([
            ("en", "Battery voltage"),
            ("zh", "电池电压"),
            ("de", "Batteriespannung"),
            ("es", "Tensión de la batería"),
            ("fr", "Tension de la batterie"),
            ("ja", "電池電圧"),
            ("ko", "배터리 전압"),
        ]),
    );
    translation_map.set_translation_key(
        "Break frequency",
        HashMap::from([
            ("en", "Break frequency"),
            ("zh", "转折频率"),
            ("de", "Grenzfrequenz"),
            ("es", "Frecuencia de corte"),
            ("fr", "Fréquence de coupure"),
            ("ja", "遮断周波数"),
            ("ko", "컷오프 주파수"),
        ]),
    );
    translation_map.set_translation_key(
        "Capacity",
        HashMap::from([
            ("en", "Capacity"),
            ("zh", "容量"),
            ("de", "Kapazität"),
            ("es", "Capacidad"),
            ("fr", "Capacité"),
            ("ja", "容量"),
            ("ko", "용량"),
        ]),
    );
    translation_map.set_translation_key(
        "Clock",
        HashMap::from([
            ("en", "Clock"),
            ("zh", "时钟"),
            ("de", "Takt"),
            ("es", "Reloj"),
            ("fr", "Horloge"),
            ("ja", "クロック"),
            ("ko", "클럭"),
        ]),
    );
    translation_map.set_translation_key(
        "Complementary state",
        HashMap::from([
            ("en", "Complementary state"),
            ("zh", "互补状态"),
            ("de", "Komplementärer Zustand"),
            ("es", "Estado complementario"),
            ("fr", "État complémentaire"),
            ("ja", "相補状態"),
            ("ko", "보수 상태"),
        ]),
    );
    translation_map.set_translation_key(
        "Computes a PID control signal from reference and actual values.",
        HashMap::from([
            (
                "en",
                "Computes a PID control signal from reference and actual values.",
            ),
            ("zh", "根据参考值和实际值计算PID控制信号。"),
            ("de", "Berechnet ein PID-Stellsignal aus Soll- und Istwert."),
            (
                "es",
                "Calcula una señal de control PID a partir de los valores de referencia y actual.",
            ),
            (
                "fr",
                "Calcule un signal de commande PID à partir des valeurs de référence et réelle.",
            ),
            ("ja", "指令値と実測値からPID制御信号を計算します。"),
            ("ko", "기준값과 실측값으로 PID 제어 신호를 계산합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Computes the sum of the first inputs minus the sum of the second inputs.",
        HashMap::from([
            (
                "en",
                "Computes the sum of the first inputs minus the sum of the second inputs.",
            ),
            ("zh", "计算第一组输入之和减去第二组输入之和。"),
            (
                "de",
                "Berechnet die Summe der ersten Eingänge abzüglich der Summe der zweiten Eingänge.",
            ),
            (
                "es",
                "Calcula la suma de las primeras entradas menos la suma de las segundas entradas.",
            ),
            (
                "fr",
                "Calcule la somme des premières entrées moins la somme des secondes entrées.",
            ),
            ("ja", "1つ目の入力の合計から2つ目の入力の合計を引きます。"),
            (
                "ko",
                "첫 번째 입력들의 합에서 두 번째 입력들의 합을 뺍니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Conductance",
        HashMap::from([
            ("en", "Conductance"),
            ("zh", "电导"),
            ("de", "Leitfähigkeit"),
            ("es", "Conductancia"),
            ("fr", "Conductance"),
            ("ja", "コンダクタンス"),
            ("ko", "컨덕턴스"),
        ]),
    );
    translation_map.set_translation_key(
        "Connection",
        HashMap::from([
            ("en", "Connection"),
            ("zh", "连接口"),
            ("de", "Anschluss"),
            ("es", "Conexión"),
            ("fr", "Connexion"),
            ("ja", "接続口"),
            ("ko", "연결 포트"),
        ]),
    );
    translation_map.set_translation_key(
        "Connects or disconnects two electric ports under control.",
        HashMap::from([
            (
                "en",
                "Connects or disconnects two electric ports under control.",
            ),
            ("zh", "在控制下连接或断开两个电气端口。"),
            (
                "de",
                "Verbindet oder trennt zwei elektrische Anschlüsse unter Steuerung.",
            ),
            (
                "es",
                "Conecta o desconecta dos puertos eléctricos bajo control.",
            ),
            (
                "fr",
                "Connecte ou déconnecte deux ports électriques sous contrôle.",
            ),
            ("ja", "制御下で2つの電気ポートを接続または切断します。"),
            ("ko", "제어 하에 두 전기 포트를 연결하거나 분리합니다."),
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
        "Consumes connected input signals without producing an output.",
        HashMap::from([
            (
                "en",
                "Consumes connected input signals without producing an output.",
            ),
            ("zh", "消耗连接的输入信号而不产生输出。"),
            (
                "de",
                "Verbraucht angeschlossene Eingangssignale ohne Ausgabe.",
            ),
            (
                "es",
                "Consume señales de entrada conectadas sin producir una salida.",
            ),
            (
                "fr",
                "Consomme les signaux d'entrée connectés sans produire de sortie.",
            ),
            ("ja", "接続された入力信号を消費し、出力は生成しません。"),
            ("ko", "연결된 입력 신호를 소비하며 출력은 만들지 않습니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Control signal",
        HashMap::from([
            ("en", "Control signal"),
            ("zh", "控制信号"),
            ("de", "Stellsignal"),
            ("es", "Señal de control"),
            ("fr", "Signal de commande"),
            ("ja", "制御信号"),
            ("ko", "제어 신호"),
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
        "Controls current between two electric ports with configured voltage and current limits.",
        HashMap::from([
            ("en", "Controls current between two electric ports with configured voltage and current limits."),
            ("zh", "在配置的电压和电流限制下控制两个电气端口之间的电流。"),
            ("de", "Regelt den Strom zwischen zwei elektrischen Anschlüssen mit konfigurierten Spannungs- und Stromgrenzen."),
            ("es", "Controla la corriente entre dos puertos eléctricos con límites de tensión y corriente configurados."),
            ("fr", "Contrôle le courant entre deux ports électriques avec des limites de tension et de courant configurées."),
            ("ja", "設定された電圧・電流制限内で2つの電気ポート間の電流を制御します。"),
            ("ko", "설정된 전압 및 전류 제한 내에서 두 전기 포트 간의 전류를 제어합니다."),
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
        "Count falling edges",
        HashMap::from([
            ("en", "Count falling edges"),
            ("zh", "计数下降沿"),
            ("de", "Fallende Flanken zählen"),
            ("es", "Contar flancos de bajada"),
            ("fr", "Compter les fronts descendants"),
            ("ja", "立ち下がりエッジをカウント"),
            ("ko", "하강 에지 카운트"),
        ]),
    );
    translation_map.set_translation_key(
        "Count rising edges",
        HashMap::from([
            ("en", "Count rising edges"),
            ("zh", "计数上升沿"),
            ("de", "Steigende Flanken zählen"),
            ("es", "Contar flancos de subida"),
            ("fr", "Compter les fronts montants"),
            ("ja", "立ち上がりエッジをカウント"),
            ("ko", "상승 에지 카운트"),
        ]),
    );
    translation_map.set_translation_key(
        "Counts enabled rising and falling edges on the input signal until reset.",
        HashMap::from([
            ("en", "Counts enabled rising and falling edges on the input signal until reset."),
            ("zh", "在复位前统计输入信号中已启用的上升沿和下降沿。"),
            (
                "de",
                "Zählt aktivierte steigende und fallende Flanken des Eingangssignals bis zum Zurücksetzen.",
            ),
            (
                "es",
                "Cuenta los flancos ascendentes y descendentes habilitados de la señal de entrada hasta el reinicio.",
            ),
            (
                "fr",
                "Compte les fronts montants et descendants activés du signal d'entrée jusqu'à la réinitialisation.",
            ),
            (
                "ja",
                "リセットされるまで入力信号の有効な立ち上がりエッジと立ち下がりエッジを数えます。",
            ),
            ("ko", "재설정될 때까지 입력 신호에서 활성화된 상승 및 하강 에지를 셉니다."),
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
        "Current",
        HashMap::from([
            ("en", "Current"),
            ("zh", "电流"),
            ("de", "Strom"),
            ("es", "Corriente"),
            ("fr", "Courant"),
            ("ja", "電流"),
            ("ko", "전류"),
        ]),
    );
    translation_map.set_translation_key(
        "Current reference",
        HashMap::from([
            ("en", "Current reference"),
            ("zh", "电流参考值"),
            ("de", "Stromsollwert"),
            ("es", "Referencia de corriente"),
            ("fr", "Référence de courant"),
            ("ja", "電流指令"),
            ("ko", "전류 기준값"),
        ]),
    );
    translation_map.set_translation_key(
        "Damping ratio",
        HashMap::from([
            ("en", "Damping ratio"),
            ("zh", "阻尼比"),
            ("de", "Dämpfungsgrad"),
            ("es", "Relación de amortiguamiento"),
            ("fr", "Coefficient d'amortissement"),
            ("ja", "減衰比"),
            ("ko", "감쇠비"),
        ]),
    );
    translation_map.set_translation_key(
        "Dead zone end",
        HashMap::from([
            ("en", "Dead zone end"),
            ("zh", "死区终点"),
            ("de", "Totzonenende"),
            ("es", "Fin de la zona muerta"),
            ("fr", "Fin de la zone morte"),
            ("ja", "デッドゾーン終了"),
            ("ko", "데드존 끝"),
        ]),
    );
    translation_map.set_translation_key(
        "Dead zone start",
        HashMap::from([
            ("en", "Dead zone start"),
            ("zh", "死区起点"),
            ("de", "Totzonenbeginn"),
            ("es", "Inicio de la zona muerta"),
            ("fr", "Début de la zone morte"),
            ("ja", "デッドゾーン開始"),
            ("ko", "데드존 시작"),
        ]),
    );
    translation_map.set_translation_key(
        "Delay time",
        HashMap::from([
            ("en", "Delay time"),
            ("zh", "延迟时间"),
            ("de", "Verzögerungszeit"),
            ("es", "Tiempo de retardo"),
            ("fr", "Temps de retard"),
            ("ja", "遅延時間"),
            ("ko", "지연 시간"),
        ]),
    );
    translation_map.set_translation_key(
        "Delays a scalar input signal by a configured time duration.",
        HashMap::from([
            (
                "en",
                "Delays a scalar input signal by a configured time duration.",
            ),
            ("zh", "将标量输入信号延迟配置的时间长度。"),
            (
                "de",
                "Verzögert ein skalares Eingangssignal um eine konfigurierte Zeitdauer.",
            ),
            (
                "es",
                "Retarda una señal de entrada escalar durante una duración de tiempo configurada.",
            ),
            (
                "fr",
                "Retarde un signal d'entrée scalaire d'une durée configurée.",
            ),
            ("ja", "スカラー入力信号を設定された時間だけ遅延させます。"),
            ("ko", "스칼라 입력 신호를 설정된 시간만큼 지연시킵니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Delays a scalar input signal by a time duration given on a second input.",
        HashMap::from([
            ("en", "Delays a scalar input signal by a time duration given on a second input."),
            ("zh", "按第二个输入给定的时间长度延迟标量输入信号。"),
            ("de", "Verzögert ein skalares Eingangssignal um eine am zweiten Eingang vorgegebene Zeitdauer."),
            ("es", "Retarda una señal de entrada escalar según la duración dada en una segunda entrada."),
            ("fr", "Retarde un signal d'entrée scalaire d'une durée fournie sur une seconde entrée."),
            ("ja", "2番目の入力で指定された時間だけスカラー入力信号を遅延させます。"),
            ("ko", "두 번째 입력에 주어진 시간만큼 스칼라 입력 신호를 지연시킵니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Delays a scalar input signal by one simulation time step.",
        HashMap::from([
            (
                "en",
                "Delays a scalar input signal by one simulation time step.",
            ),
            ("zh", "将标量输入信号延迟一个仿真时间步长。"),
            (
                "de",
                "Verzögert ein skalares Eingangssignal um einen Simulationszeitschritt.",
            ),
            (
                "es",
                "Retarda una señal de entrada escalar un paso de tiempo de simulación.",
            ),
            (
                "fr",
                "Retarde un signal d'entrée scalaire d'un pas de temps de simulation.",
            ),
            (
                "ja",
                "スカラー入力信号を1シミュレーション刻みだけ遅延させます。",
            ),
            (
                "ko",
                "스칼라 입력 신호를 한 시뮬레이션 시간 간격만큼 지연시킵니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Derivative",
        HashMap::from([
            ("en", "Derivative"),
            ("zh", "微分"),
            ("de", "Ableitung"),
            ("es", "Derivada"),
            ("fr", "Dérivée"),
            ("ja", "微分値"),
            ("ko", "미분값"),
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
        "Discharge exponent",
        HashMap::from([
            ("en", "Discharge exponent"),
            ("zh", "放电指数"),
            ("de", "Entladungs-Exponent"),
            ("es", "Exponente de descarga"),
            ("fr", "Exposant de décharge"),
            ("ja", "放電指数"),
            ("ko", "방전 지수"),
        ]),
    );
    translation_map.set_translation_key(
        "Divides the first scalar input by the second.",
        HashMap::from([
            ("en", "Divides the first scalar input by the second."),
            ("zh", "用第一个标量输入除以第二个。"),
            (
                "de",
                "Dividiert den ersten skalaren Eingang durch den zweiten.",
            ),
            ("es", "Divide la primera entrada escalar entre la segunda."),
            ("fr", "Divise la première entrée scalaire par la seconde."),
            ("ja", "1つ目のスカラー入力を2つ目で割ります。"),
            ("ko", "첫 번째 스칼라 입력을 두 번째로 나눕니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Domain error",
        HashMap::from([
            ("en", "Domain error"),
            ("zh", "定义域错误"),
            ("de", "Definitionsbereichsfehler"),
            ("es", "Error de dominio"),
            ("fr", "Erreur de domaine"),
            ("ja", "定義域エラー"),
            ("ko", "정의역 오류"),
        ]),
    );
    translation_map.set_translation_key(
        "Duty cycle",
        HashMap::from([
            ("en", "Duty cycle"),
            ("zh", "占空比"),
            ("de", "Tastverhältnis"),
            ("es", "Ciclo de trabajo"),
            ("fr", "Rapport cyclique"),
            ("ja", "デューティ比"),
            ("ko", "듀티 사이클"),
        ]),
    );
    translation_map.set_translation_key(
        "EMF constant",
        HashMap::from([
            ("en", "EMF constant"),
            ("zh", "电动势常数"),
            ("de", "EMK-Konstante"),
            ("es", "Constante FEM"),
            ("fr", "Constante FCEM"),
            ("ja", "起電力定数"),
            ("ko", "기전력 상수"),
        ]),
    );
    translation_map.set_translation_key(
        "False",
        HashMap::from([
            ("en", "False"),
            ("zh", "假"),
            ("de", "Falsch"),
            ("es", "Falso"),
            ("fr", "Faux"),
            ("ja", "偽"),
            ("ko", "거짓"),
        ]),
    );
    translation_map.set_translation_key(
        "Filters a scalar input with a first-order high-pass filter.",
        HashMap::from([
            (
                "en",
                "Filters a scalar input with a first-order high-pass filter.",
            ),
            ("zh", "使用一阶高通滤波器对标量输入进行滤波。"),
            (
                "de",
                "Filtert ein skalares Eingangssignal mit einem Hochpassfilter erster Ordnung.",
            ),
            (
                "es",
                "Filtra una entrada escalar con un filtro paso alto de primer orden.",
            ),
            (
                "fr",
                "Filtre une entrée scalaire avec un filtre passe-haut du premier ordre.",
            ),
            (
                "ja",
                "1次ハイパスフィルタでスカラー入力をフィルタリングします。",
            ),
            ("ko", "1차 고역 통과 필터로 스칼라 입력을 필터링합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Filters a scalar input with a first-order low-pass filter.",
        HashMap::from([
            (
                "en",
                "Filters a scalar input with a first-order low-pass filter.",
            ),
            ("zh", "使用一阶低通滤波器对标量输入进行滤波。"),
            (
                "de",
                "Filtert einen skalaren Eingang mit einem Tiefpass erster Ordnung.",
            ),
            (
                "es",
                "Filtra una entrada escalar con un filtro pasa bajos de primer orden.",
            ),
            (
                "fr",
                "Filtre une entrée scalaire avec un filtre passe-bas du premier ordre.",
            ),
            ("ja", "一次ローパスフィルタでスカラー入力をフィルタします。"),
            ("ko", "1차 저역 통과 필터로 스칼라 입력을 필터링합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Filters a scalar input with a first-order transfer function.",
        HashMap::from([
            (
                "en",
                "Filters a scalar input with a first-order transfer function.",
            ),
            ("zh", "使用一阶传递函数对标量输入进行滤波。"),
            (
                "de",
                "Filtert einen skalaren Eingang mit einer Transferfunktion erster Ordnung.",
            ),
            (
                "es",
                "Filtra una entrada escalar con una función de transferencia de primer orden.",
            ),
            (
                "fr",
                "Filtre une entrée scalaire avec une fonction de transfert du premier ordre.",
            ),
            ("ja", "一次伝達関数でスカラー入力をフィルタします。"),
            ("ko", "1차 전달함수로 스칼라 입력을 필터링합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Filters a scalar input with a second-order high-pass filter.",
        HashMap::from([
            (
                "en",
                "Filters a scalar input with a second-order high-pass filter.",
            ),
            ("zh", "使用二阶高通滤波器对标量输入进行滤波。"),
            (
                "de",
                "Filtert ein skalares Eingangssignal mit einem Hochpassfilter zweiter Ordnung.",
            ),
            (
                "es",
                "Filtra una entrada escalar con un filtro paso alto de segundo orden.",
            ),
            (
                "fr",
                "Filtre une entrée scalaire avec un filtre passe-haut du second ordre.",
            ),
            (
                "ja",
                "2次ハイパスフィルタでスカラー入力をフィルタリングします。",
            ),
            ("ko", "2차 고역 통과 필터로 스칼라 입력을 필터링합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Filters a scalar input with a second-order low-pass filter.",
        HashMap::from([
            (
                "en",
                "Filters a scalar input with a second-order low-pass filter.",
            ),
            ("zh", "使用二阶低通滤波器对标量输入进行滤波。"),
            (
                "de",
                "Filtert ein skalares Eingangssignal mit einem Tiefpassfilter zweiter Ordnung.",
            ),
            (
                "es",
                "Filtra una entrada escalar con un filtro paso bajo de segundo orden.",
            ),
            (
                "fr",
                "Filtre une entrée scalaire avec un filtre passe-bas du second ordre.",
            ),
            (
                "ja",
                "2次ローパスフィルタでスカラー入力をフィルタリングします。",
            ),
            ("ko", "2차 저역 통과 필터로 스칼라 입력을 필터링합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Filters a scalar input with a second-order transfer function.",
        HashMap::from([
            (
                "en",
                "Filters a scalar input with a second-order transfer function.",
            ),
            ("zh", "使用二阶传递函数对标量输入进行滤波。"),
            (
                "de",
                "Filtert einen skalaren Eingang mit einer Transferfunktion zweiter Ordnung.",
            ),
            (
                "es",
                "Filtra una entrada escalar con una función de transferencia de segundo orden.",
            ),
            (
                "fr",
                "Filtre une entrée scalaire avec une fonction de transfert du second ordre.",
            ),
            ("ja", "二次伝達関数でスカラー入力をフィルタします。"),
            ("ko", "2차 전달함수로 스칼라 입력을 필터링합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "First input",
        HashMap::from([
            ("en", "First input"),
            ("zh", "第一输入"),
            ("de", "Erster Eingang"),
            ("es", "Primera entrada"),
            ("fr", "Première entrée"),
            ("ja", "第1入力"),
            ("ko", "첫 번째 입력"),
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
        "Frequency",
        HashMap::from([
            ("en", "Frequency"),
            ("zh", "频率"),
            ("de", "Frequenz"),
            ("es", "Frecuencia"),
            ("fr", "Fréquence"),
            ("ja", "周波数"),
            ("ko", "주파수"),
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
        "Imposes a configured current on an electric connection point.",
        HashMap::from([
            (
                "en",
                "Imposes a configured current on an electric connection point.",
            ),
            ("zh", "对电气连接点施加配置的电流。"),
            (
                "de",
                "Erzwingt einen konfigurierten Strom an einem elektrischen Anschlusspunkt.",
            ),
            (
                "es",
                "Impone una corriente configurada a un punto de conexión eléctrico.",
            ),
            (
                "fr",
                "Impose un courant configuré à un point de connexion électrique.",
            ),
            ("ja", "設定された電流を電気接続点に強制します。"),
            ("ko", "설정된 전류를 전기 연결점에 강제합니다."),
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
        "Imposes a configured voltage on an electric connection point.",
        HashMap::from([
            (
                "en",
                "Imposes a configured voltage on an electric connection point.",
            ),
            ("zh", "对电气连接点施加配置的电压。"),
            (
                "de",
                "Erzwingt eine konfigurierte Spannung an einem elektrischen Anschlusspunkt.",
            ),
            (
                "es",
                "Impone una tensión configurada a un punto de conexión eléctrico.",
            ),
            (
                "fr",
                "Impose une tension configurée à un point de connexion électrique.",
            ),
            ("ja", "設定された電圧を電気接続点に強制します。"),
            ("ko", "설정된 전압을 전기 연결점에 강제합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Imposes a configured voltage on multiple electric connections.",
        HashMap::from([
            (
                "en",
                "Imposes a configured voltage on multiple electric connections.",
            ),
            ("zh", "在多个电气连接上施加配置的电压。"),
            (
                "de",
                "Prägt mehreren elektrischen Anschlüssen eine konfigurierte Spannung auf.",
            ),
            (
                "es",
                "Impone una tensión configurada en múltiples conexiones eléctricas.",
            ),
            (
                "fr",
                "Impose une tension configurée sur plusieurs connexions électriques.",
            ),
            ("ja", "複数の電気接続に設定された電圧を印加します。"),
            ("ko", "여러 전기 연결에 설정된 전압을 인가합니다."),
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
        "Initial value",
        HashMap::from([
            ("en", "Initial value"),
            ("zh", "初始值"),
            ("de", "Anfangswert"),
            ("es", "Valor inicial"),
            ("fr", "Valeur initiale"),
            ("ja", "初期値"),
            ("ko", "초기값"),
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
        "Input 1",
        HashMap::from([
            ("en", "Input 1"),
            ("zh", "输入1"),
            ("de", "Eingang 1"),
            ("es", "Entrada 1"),
            ("fr", "Entrée 1"),
            ("ja", "入力1"),
            ("ko", "입력 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Input 2",
        HashMap::from([
            ("en", "Input 2"),
            ("zh", "输入2"),
            ("de", "Eingang 2"),
            ("es", "Entrada 2"),
            ("fr", "Entrée 2"),
            ("ja", "入力2"),
            ("ko", "입력 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Input 3",
        HashMap::from([
            ("en", "Input 3"),
            ("zh", "输入 3"),
            ("de", "Eingang 3"),
            ("es", "Entrada 3"),
            ("fr", "Entrée 3"),
            ("ja", "入力 3"),
            ("ko", "입력 3"),
        ]),
    );
    translation_map.set_translation_key(
        "Input 4",
        HashMap::from([
            ("en", "Input 4"),
            ("zh", "输入 4"),
            ("de", "Eingang 4"),
            ("es", "Entrada 4"),
            ("fr", "Entrée 4"),
            ("ja", "入力 4"),
            ("ko", "입력 4"),
        ]),
    );
    translation_map.set_translation_key(
        "Input selection",
        HashMap::from([
            ("en", "Input selection"),
            ("zh", "输入选择"),
            ("de", "Eingangsauswahl"),
            ("es", "Selección de entrada"),
            ("fr", "Sélection d'entrée"),
            ("ja", "入力選択"),
            ("ko", "입력 선택"),
        ]),
    );
    translation_map.set_translation_key(
        "Integral control signal",
        HashMap::from([
            ("en", "Integral control signal"),
            ("zh", "积分控制信号"),
            ("de", "Signal des Integralanteils"),
            ("es", "Señal de control integral"),
            ("fr", "Signal de commande intégral"),
            ("ja", "積分制御信号"),
            ("ko", "적분 제어 신호"),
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
        "Integrates a scalar input signal over time.",
        HashMap::from([
            ("en", "Integrates a scalar input signal over time."),
            ("zh", "对标量输入信号进行时间积分。"),
            (
                "de",
                "Integriert ein skalares Eingangssignal über die Zeit.",
            ),
            (
                "es",
                "Integra una señal de entrada escalar a lo largo del tiempo.",
            ),
            ("fr", "Intègre un signal d'entrée scalaire dans le temps."),
            ("ja", "スカラー入力信号を時間積分します。"),
            ("ko", "스칼라 입력 신호를 시간 적분합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Interpolates a scalar output from a one-dimensional lookup table.",
        HashMap::from([
            ("en", "Interpolates a scalar output from a one-dimensional lookup table."),
            ("zh", "从一维查找表中插值输出标量。"),
            ("de", "Interpoliert einen skalaren Ausgang aus einer eindimensionalen Nachschlagetabelle."),
            ("es", "Interpola una salida escalar a partir de una tabla de búsqueda unidimensional."),
            ("fr", "Interpole une sortie scalaire à partir d'une table de correspondance unidimensionnelle."),
            ("ja", "1次元ルックアップテーブルからスカラー出力を補間します。"),
            ("ko", "1차원 룩업 테이블에서 스칼라 출력을 보간합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Interpolates a scalar output from a two-dimensional lookup table.",
        HashMap::from([
            ("en", "Interpolates a scalar output from a two-dimensional lookup table."),
            ("zh", "从二维查找表中插值输出标量。"),
            ("de", "Interpoliert einen skalaren Ausgang aus einer zweidimensionalen Nachschlagetabelle."),
            ("es", "Interpola una salida escalar a partir de una tabla de búsqueda bidimensional."),
            ("fr", "Interpole une sortie scalaire à partir d'une table de correspondance bidimensionnelle."),
            ("ja", "2次元ルックアップテーブルからスカラー出力を補間します。"),
            ("ko", "2차원 룩업 테이블에서 스칼라 출력을 보간합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Inverts a scalar input.",
        HashMap::from([
            ("en", "Inverts a scalar input."),
            ("zh", "对标量输入取反。"),
            ("de", "Invertiert einen skalaren Eingang."),
            ("es", "Invierte una entrada escalar."),
            ("fr", "Inverse une entrée scalaire."),
            ("ja", "スカラー入力を反転します。"),
            ("ko", "스칼라 입력을 반전합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "J input",
        HashMap::from([
            ("en", "J input"),
            ("zh", "J输入"),
            ("de", "J-Eingang"),
            ("es", "Entrada J"),
            ("fr", "Entrée J"),
            ("ja", "J入力"),
            ("ko", "J 입력"),
        ]),
    );
    translation_map.set_translation_key(
        "K input",
        HashMap::from([
            ("en", "K input"),
            ("zh", "K输入"),
            ("de", "K-Eingang"),
            ("es", "Entrada K"),
            ("fr", "Entrée K"),
            ("ja", "K入力"),
            ("ko", "K 입력"),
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
        "Lead frequency",
        HashMap::from([
            ("en", "Lead frequency"),
            ("zh", "超前频率"),
            ("de", "Vorhaltfrequenz"),
            ("es", "Frecuencia de adelanto"),
            ("fr", "Fréquence d'avance"),
            ("ja", "進み周波数"),
            ("ko", "리드 주파수"),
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
        "Limited error",
        HashMap::from([
            ("en", "Limited error"),
            ("zh", "受限误差"),
            ("de", "Begrenzter Fehler"),
            ("es", "Error limitado"),
            ("fr", "Erreur limitée"),
            ("ja", "制限誤差"),
            ("ko", "제한 오차"),
        ]),
    );
    translation_map.set_translation_key(
        "Limits a scalar input to the configured upper and lower limits.",
        HashMap::from([
            (
                "en",
                "Limits a scalar input to the configured upper and lower limits.",
            ),
            ("zh", "将标量输入限制在配置的上下限之间。"),
            (
                "de",
                "Begrenzt einen skalaren Eingang auf die konfigurierte obere und untere Grenze.",
            ),
            (
                "es",
                "Limita una entrada escalar a los límites superior e inferior configurados.",
            ),
            (
                "fr",
                "Limite une entrée scalaire aux limites supérieure et inférieure configurées.",
            ),
            ("ja", "スカラー入力を設定された上限・下限に制限します。"),
            ("ko", "스칼라 입력을 설정된 상한과 하한으로 제한합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Limits the rate of change of a scalar input.",
        HashMap::from([
            ("en", "Limits the rate of change of a scalar input."),
            ("zh", "限制标量输入的变化速率。"),
            ("de", "Begrenzt die Änderungsrate eines skalaren Eingangs."),
            ("es", "Limita la tasa de cambio de una entrada escalar."),
            (
                "fr",
                "Limite la vitesse de variation d'une entrée scalaire.",
            ),
            ("ja", "スカラー入力の変化速率を制限します。"),
            ("ko", "스칼라 입력의 변화율을 제한합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Load moment of inertia",
        HashMap::from([
            ("en", "Load moment of inertia"),
            ("zh", "负载转动惯量"),
            ("de", "Lastträgheitsmoment"),
            ("es", "Momento de inercia de la carga"),
            ("fr", "Moment d'inertie de la charge"),
            ("ja", "負荷慣性モーメント"),
            ("ko", "부하 관성 모멘트"),
        ]),
    );
    translation_map.set_translation_key(
        "Load viscous friction",
        HashMap::from([
            ("en", "Load viscous friction"),
            ("zh", "负载粘性摩擦"),
            ("de", "Viskose Lastreibung"),
            ("es", "Fricción viscosa de la carga"),
            ("fr", "Frottement visqueux de la charge"),
            ("ja", "負荷粘性摩擦"),
            ("ko", "부하 점성 마찰"),
        ]),
    );
    translation_map.set_translation_key(
        "Lookup table",
        HashMap::from([
            ("en", "Lookup table"),
            ("zh", "查找表"),
            ("de", "Nachschlagetabelle"),
            ("es", "Tabla de búsqueda"),
            ("fr", "Table de correspondance"),
            ("ja", "ルックアップテーブル"),
            ("ko", "룩업 테이블"),
        ]),
    );
    translation_map.set_translation_key(
        "Lower limit",
        HashMap::from([
            ("en", "Lower limit"),
            ("zh", "下限"),
            ("de", "Untere Grenze"),
            ("es", "Límite inferior"),
            ("fr", "Limite inférieure"),
            ("ja", "下限値"),
            ("ko", "하한"),
        ]),
    );
    translation_map.set_translation_key(
        "Lower threshold",
        HashMap::from([
            ("en", "Lower threshold"),
            ("zh", "下阈值"),
            ("de", "Unterer Schwellenwert"),
            ("es", "Umbral inferior"),
            ("fr", "Seuil inférieur"),
            ("ja", "下限しきい値"),
            ("ko", "하한 임계값"),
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
        "Maximum current",
        HashMap::from([
            ("en", "Maximum current"),
            ("zh", "最大电流"),
            ("de", "Maximaler Strom"),
            ("es", "Corriente máxima"),
            ("fr", "Courant maximal"),
            ("ja", "最大電流"),
            ("ko", "최대 전류"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum decrease rate",
        HashMap::from([
            ("en", "Maximum decrease rate"),
            ("zh", "最大减小率"),
            ("de", "Maximale Abfallrate"),
            ("es", "Tasa máxima de disminución"),
            ("fr", "Taux de diminution maximal"),
            ("ja", "最大下降率"),
            ("ko", "최대 감소율"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum delay",
        HashMap::from([
            ("en", "Maximum delay"),
            ("zh", "最大延迟"),
            ("de", "Maximale Verzögerung"),
            ("es", "Retardo máximo"),
            ("fr", "Retard maximal"),
            ("ja", "最大遅延"),
            ("ko", "최대 지연"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum increase rate",
        HashMap::from([
            ("en", "Maximum increase rate"),
            ("zh", "最大增长率"),
            ("de", "Maximale Anstiegsrate"),
            ("es", "Tasa máxima de aumento"),
            ("fr", "Taux d'augmentation maximal"),
            ("ja", "最大上昇率"),
            ("ko", "최대 증가율"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum output",
        HashMap::from([
            ("en", "Maximum output"),
            ("zh", "最大输出"),
            ("de", "Maximale Ausgabe"),
            ("es", "Salida máxima"),
            ("fr", "Sortie maximale"),
            ("ja", "最大出力"),
            ("ko", "최대 출력"),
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
        "Maximum slip factor",
        HashMap::from([
            ("en", "Maximum slip factor"),
            ("zh", "最大转差率"),
            ("de", "Maximaler Schlupffaktor"),
            ("es", "Factor de deslizamiento máximo"),
            ("fr", "Coefficient de glissement maximal"),
            ("ja", "最大すべり係数"),
            ("ko", "최대 슬립 계수"),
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
        "Maximum voltage",
        HashMap::from([
            ("en", "Maximum voltage"),
            ("zh", "最大电压"),
            ("de", "Maximale Spannung"),
            ("es", "Tensión máxima"),
            ("fr", "Tension maximale"),
            ("ja", "最大電圧"),
            ("ko", "최대 전압"),
        ]),
    );
    translation_map.set_translation_key(
        "Mean",
        HashMap::from([
            ("en", "Mean"),
            ("zh", "均值"),
            ("de", "Mittelwert"),
            ("es", "Media"),
            ("fr", "Moyenne"),
            ("ja", "平均"),
            ("ko", "평균"),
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
        "Measures the current through an electric connection point.",
        HashMap::from([
            (
                "en",
                "Measures the current through an electric connection point.",
            ),
            ("zh", "测量流过电气连接点的电流。"),
            (
                "de",
                "Miss den Strom durch einen elektrischen Anschlusspunkt.",
            ),
            (
                "es",
                "Mide la corriente a través de un punto de conexión eléctrico.",
            ),
            (
                "fr",
                "Mesure le courant à travers un point de connexion électrique.",
            ),
            ("ja", "電気接続点を流れる電流を測定します。"),
            ("ko", "전기 연결점을 통과하는 전류를 측정합니다."),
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
        "Measures the voltage at an electric connection point.",
        HashMap::from([
            (
                "en",
                "Measures the voltage at an electric connection point.",
            ),
            ("zh", "测量电气连接点处的电压。"),
            (
                "de",
                "Miss die Spannung an einem elektrischen Anschlusspunkt.",
            ),
            ("es", "Mide la tensión en un punto de conexión eléctrico."),
            (
                "fr",
                "Mesure la tension en un point de connexion électrique.",
            ),
            ("ja", "電気接続点の電圧を測定します。"),
            ("ko", "전기 연결점의 전압을 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures voltage and current at an electric connection point.",
        HashMap::from([
            (
                "en",
                "Measures voltage and current at an electric connection point.",
            ),
            ("zh", "测量电气连接点处的电压和电流。"),
            (
                "de",
                "Misst Spannung und Strom an einem elektrischen Anschlusspunkt.",
            ),
            (
                "es",
                "Mide la tensión y la corriente en un punto de conexión eléctrico.",
            ),
            (
                "fr",
                "Mesure la tension et le courant à un point de connexion électrique.",
            ),
            ("ja", "電気接続点の電圧と電流を測定します。"),
            ("ko", "전기 연결 지점의 전압과 전류를 측정합니다."),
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
        "Minimum current",
        HashMap::from([
            ("en", "Minimum current"),
            ("zh", "最小电流"),
            ("de", "Minimaler Strom"),
            ("es", "Corriente mínima"),
            ("fr", "Courant minimal"),
            ("ja", "最小電流"),
            ("ko", "최소 전류"),
        ]),
    );
    translation_map.set_translation_key(
        "Minimum output",
        HashMap::from([
            ("en", "Minimum output"),
            ("zh", "最小输出"),
            ("de", "Minimale Ausgabe"),
            ("es", "Salida mínima"),
            ("fr", "Sortie minimale"),
            ("ja", "最小出力"),
            ("ko", "최소 출력"),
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
        "Minimum voltage",
        HashMap::from([
            ("en", "Minimum voltage"),
            ("zh", "最小电压"),
            ("de", "Minimale Spannung"),
            ("es", "Tensión mínima"),
            ("fr", "Tension minimale"),
            ("ja", "最小電圧"),
            ("ko", "최소 전압"),
        ]),
    );
    translation_map.set_translation_key(
        "Models an averaged PWM DC-to-DC converter controlled by a duty-cycle input.",
        HashMap::from([
            ("en", "Models an averaged PWM DC-to-DC converter controlled by a duty-cycle input."),
            ("zh", "由占空比输入控制的平均PWM直流-直流变换器模型。"),
            ("de", "Modelliert einen gemittelten PWM-Gleichspannungswandler, gesteuert über ein Tastverhältnis-Eingangssignal."),
            ("es", "Modela un convertidor CC-CC PWM promediado controlado por una entrada de ciclo de trabajo."),
            ("fr", "Modélise un convertisseur CC-CC MLI moyenné commandé par une entrée de rapport cyclique."),
            ("ja", "デューティ比入力で制御される平均化PWM直流コンバータをモデル化します。"),
            ("ko", "듀티 사이클 입력으로 제어되는 평균화 PWM 직류-직류 변환기를 모델링합니다."),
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
        "Multiplies two scalar input signals.",
        HashMap::from([
            ("en", "Multiplies two scalar input signals."),
            ("zh", "将两个标量输入信号相乘。"),
            ("de", "Multipliziert zwei skalare Eingangssignale."),
            ("es", "Multiplica dos señales de entrada escalares."),
            ("fr", "Multiplie deux signaux d'entrée scalaires."),
            ("ja", "2つのスカラー入力信号を乗算します。"),
            ("ko", "두 개의 스칼라 입력 신호를 곱합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Nominal voltage",
        HashMap::from([
            ("en", "Nominal voltage"),
            ("zh", "标称电压"),
            ("de", "Nennspannung"),
            ("es", "Tensión nominal"),
            ("fr", "Tension nominale"),
            ("ja", "公称電圧"),
            ("ko", "정격 전압"),
        ]),
    );
    translation_map.set_translation_key(
        "Number of poles",
        HashMap::from([
            ("en", "Number of poles"),
            ("zh", "极数"),
            ("de", "Polzahl"),
            ("es", "Número de polos"),
            ("fr", "Nombre de pôles"),
            ("ja", "極数"),
            ("ko", "극 수"),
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
        "Off-state resistance",
        HashMap::from([
            ("en", "Off-state resistance"),
            ("zh", "关断电阻"),
            ("de", "Ausschaltwiderstand"),
            ("es", "Resistencia en estado apagado"),
            ("fr", "Résistance à l'état bloqué"),
            ("ja", "オフ状態抵抗"),
            ("ko", "오프 상태 저항"),
        ]),
    );
    translation_map.set_translation_key(
        "Offset",
        HashMap::from([
            ("en", "Offset"),
            ("zh", "偏移"),
            ("de", "Versatz"),
            ("es", "Desplazamiento"),
            ("fr", "Décalage"),
            ("ja", "オフセット"),
            ("ko", "오프셋"),
        ]),
    );
    translation_map.set_translation_key(
        "On-state resistance",
        HashMap::from([
            ("en", "On-state resistance"),
            ("zh", "导通电阻"),
            ("de", "Einschaltwiderstand"),
            ("es", "Resistencia en estado encendido"),
            ("fr", "Résistance à l'état passant"),
            ("ja", "オン状態抵抗"),
            ("ko", "온 상태 저항"),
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
        "Output 1",
        HashMap::from([
            ("en", "Output 1"),
            ("zh", "输出 1"),
            ("de", "Ausgang 1"),
            ("es", "Salida 1"),
            ("fr", "Sortie 1"),
            ("ja", "出力 1"),
            ("ko", "출력 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Output 2",
        HashMap::from([
            ("en", "Output 2"),
            ("zh", "输出 2"),
            ("de", "Ausgang 2"),
            ("es", "Salida 2"),
            ("fr", "Sortie 2"),
            ("ja", "出力 2"),
            ("ko", "출력 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Output 3",
        HashMap::from([
            ("en", "Output 3"),
            ("zh", "输出 3"),
            ("de", "Ausgang 3"),
            ("es", "Salida 3"),
            ("fr", "Sortie 3"),
            ("ja", "出力 3"),
            ("ko", "출력 3"),
        ]),
    );
    translation_map.set_translation_key(
        "Output 4",
        HashMap::from([
            ("en", "Output 4"),
            ("zh", "输出 4"),
            ("de", "Ausgang 4"),
            ("es", "Salida 4"),
            ("fr", "Sortie 4"),
            ("ja", "出力 4"),
            ("ko", "출력 4"),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a base value that ramps by the amplitude between the start time and the stop time.",
        HashMap::from([
            ("en", "Outputs a base value that ramps by the amplitude between the start time and the stop time."),
            ("zh", "输出在开始时间和停止时间之间按幅值线性增长的基础值。"),
            ("de", "Gibt einen Grundwert aus, der zwischen Startzeit und Stoppzeit um die Amplitude ansteigt."),
            ("es", "Salta un valor base que aumenta linealmente por la amplitud entre el inicio y el final."),
            ("fr", "Fournit une valeur de base qui augmente linéairement de l'amplitude entre l'instant de début et celui de fin."),
            ("ja", "開始時刻から停止時刻まで振幅だけランプ変化する場合の基準値を出力します。"),
            ("ko", "시작 시각부터 종료 시각까지 진폭만큼 증가하는 기준값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a base value that rises by the amplitude at the start time and returns at the stop time.",
        HashMap::from([
            ("en", "Outputs a base value that rises by the amplitude at the start time and returns at the stop time."),
            ("zh", "输出在开始时刻按幅值跃升、并在停止时刻返回的基础值。"),
            ("de", "Gibt einen Grundwert aus, der zur Startzeit um die Amplitude springt und zur Stoppzeit zurückkehrt."),
            ("es", "Salta un valor base que sube por la amplitud al inicio y vuelve al final."),
            ("fr", "Fournit une valeur de base qui monte de l'amplitude au début et redescend à la fin."),
            ("ja", "開始時刻に振幅だけ立ち上がり、停止時刻に戻る基準値を出力します。"),
            ("ko", "시작 시각에 진폭만큼 올라갔다가 종료 시각에 돌아오는 기준값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a base value that steps by the amplitude at the step time.",
        HashMap::from([
            ("en", "Outputs a base value that steps by the amplitude at the step time."),
            ("zh", "输出在阶跃时刻按幅值跃变的基础值。"),
            ("de", "Gibt einen Grundwert aus, der zur Stufe um die Amplitude springt."),
            ("es", "Salta un valor base que aumenta por la amplitud en el instante del escalón."),
            ("fr", "Fournit une valeur de base qui passe par un marche de l'amplitude à l'instant du marche."),
            ("ja", "ステップ時刻に振幅だけ変化する基準値を出力します。"),
            ("ko", "계단 시각에 진폭만큼 변하는 기준값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a configured constant value.",
        HashMap::from([
            ("en", "Outputs a configured constant value."),
            ("zh", "输出配置的常数值。"),
            ("de", "Gibt einen konfigurierten Konstantwert aus."),
            ("es", "Salta un valor constante configurado."),
            ("fr", "Fournit une valeur constante configurée."),
            ("ja", "設定された定数値を出力します。"),
            ("ko", "설정된 상수 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a periodic pulse wave with configured frequency and duty cycle.",
        HashMap::from([
            ("en", "Outputs a periodic pulse wave with configured frequency and duty cycle."),
            ("zh", "输出具有配置频率和占空比的周期脉冲波。"),
            ("de", "Gibt eine periodische Pulswelle mit konfigurierter Frequenz und Tastverhältnis aus."),
            ("es", "Emite una onda de pulsos periódica con frecuencia y ciclo de trabajo configurados."),
            ("fr", "Produit une onde impulsionnelle périodique avec fréquence et rapport cyclique configurés."),
            ("ja", "設定された周波数とデューティ比の周期パルス波を出力します。"),
            ("ko", "설정된 주파수와 듀티 사이클의 주기적 펄스파를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a random scalar noise signal with configured mean and standard deviation.",
        HashMap::from([
            ("en", "Outputs a random scalar noise signal with configured mean and standard deviation."),
            ("zh", "输出具有配置均值和标准差的随机标量噪声信号。"),
            ("de", "Gibt ein zufälliges skalares Rauschsignal mit konfiguriertem Mittelwert und Standardabweichung aus."),
            ("es", "Emite una señal de ruido escalar aleatoria con media y desviación estándar configuradas."),
            ("fr", "Produit un signal de bruit scalaire aléatoire avec moyenne et écart type configurés."),
            ("ja", "設定された平均と標準偏差のランダムスカラーノイズ信号を出力します。"),
            ("ko", "설정된 평균과 표준 편차를 가진 무작위 스칼라 잡음 신호를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a sine wave with the configured amplitude, frequency, and offset.",
        HashMap::from([
            (
                "en",
                "Outputs a sine wave with the configured amplitude, frequency, and offset.",
            ),
            ("zh", "输出具有配置幅值、频率和偏移的正弦波。"),
            (
                "de",
                "Gibt eine Sinuswelle mit konfigurierter Amplitude, Frequenz und Versatz aus.",
            ),
            (
                "es",
                "Salta una onda sinusoidal con amplitud, frecuencia y desplazamiento configurados.",
            ),
            (
                "fr",
                "Fournit une onde sinusoïdale avec amplitude, fréquence et décalage configurés.",
            ),
            (
                "ja",
                "設定された振幅・周波数・オフセットの正弦波を出力します。",
            ),
            ("ko", "설정된 진폭·주파수·오프셋의 정현파를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a smooth step transition between the base value and amplitude.",
        HashMap::from([
            (
                "en",
                "Outputs a smooth step transition between the base value and amplitude.",
            ),
            ("zh", "输出基准值与幅值之间的平滑阶跃过渡。"),
            (
                "de",
                "Gibt einen sanften Sprungübergang zwischen Basiswert und Amplitude aus.",
            ),
            (
                "es",
                "Emite una transición escalonada suave entre el valor base y la amplitud.",
            ),
            (
                "fr",
                "Produit une transition en échelon lissée entre la valeur de base et l'amplitude.",
            ),
            ("ja", "基準値と振幅の間の滑らかなステップ遷移を出力します。"),
            (
                "ko",
                "기본값과 진폭 사이의 부드러운 스텝 전환을 출력합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a square wave with the configured base value, amplitude, and frequency.",
        HashMap::from([
            (
                "en",
                "Outputs a square wave with the configured base value, amplitude, and frequency.",
            ),
            ("zh", "输出具有配置基准值、幅值和频率的方波。"),
            (
                "de",
                "Gibt eine Rechteckwelle mit konfiguriertem Grundwert, Amplitude und Frequenz aus.",
            ),
            (
                "es",
                "Salta una onda cuadrada con valor base, amplitud y frecuencia configurados.",
            ),
            (
                "fr",
                "Fournit une onde carrée avec valeur de base, amplitude et fréquence configurées.",
            ),
            ("ja", "設定された基準値・振幅・周波数の矩形波を出力します。"),
            ("ko", "설정된 기준값·진폭·주파수의 사각파를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs a staircase signal stepping at regular intervals.",
        HashMap::from([
            (
                "en",
                "Outputs a staircase signal stepping at regular intervals.",
            ),
            ("zh", "输出按固定时间间隔递进的阶梯信号。"),
            (
                "de",
                "Gibt ein Treppensignal mit regelmäßigen Stufenintervallen aus.",
            ),
            (
                "es",
                "Emite una señal en escalera con incrementos a intervalos regulares.",
            ),
            (
                "fr",
                "Produit un signal en escalier progressant à intervalles réguliers.",
            ),
            ("ja", "一定間隔で段階的に変化する階段信号を出力します。"),
            (
                "ko",
                "일정한 간격으로 단계적으로 변하는 계단 신호를 출력합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the absolute value of a scalar input.",
        HashMap::from([
            ("en", "Outputs the absolute value of a scalar input."),
            ("zh", "输出标量输入的绝对值。"),
            ("de", "Gibt den Absolutwert eines skalaren Eingangs aus."),
            ("es", "Salta el valor absoluto de una entrada escalar."),
            ("fr", "Fournit la valeur absolue d'une entrée scalaire."),
            ("ja", "スカラー入力の絶対値を出力します。"),
            ("ko", "스칼라 입력의 절대값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the base-10 logarithm of a scalar input signal.",
        HashMap::from([
            (
                "en",
                "Outputs the base-10 logarithm of a scalar input signal.",
            ),
            ("zh", "输出标量输入信号的以10为底对数。"),
            (
                "de",
                "Gibt den dekadischen Logarithmus eines skalaren Eingangssignals aus.",
            ),
            (
                "es",
                "Emite el logaritmo en base 10 de una señal de entrada escalar.",
            ),
            (
                "fr",
                "Produit le logarithme décimal d'un signal d'entrée scalaire.",
            ),
            ("ja", "スカラー入力信号の常用対数を出力します。"),
            ("ko", "스칼라 입력 신호의 상용로그를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the cosine of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the cosine of a scalar input signal."),
            ("zh", "输出标量输入信号的余弦值。"),
            ("de", "Gibt den Kosinus eines skalaren Eingangssignals aus."),
            ("es", "Emite el coseno de una señal de entrada escalar."),
            ("fr", "Produit le cosinus d'un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号の余弦を出力します。"),
            ("ko", "스칼라 입력 신호의 코사인 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the current simulation time step.",
        HashMap::from([
            ("en", "Outputs the current simulation time step."),
            ("zh", "输出当前仿真时间步长。"),
            ("de", "Gibt den aktuellen Simulationszeitschritt aus."),
            ("es", "Emite el paso de tiempo actual de la simulación."),
            ("fr", "Produit le pas de temps actuel de la simulation."),
            ("ja", "現在のシミュレーション時間刻みを出力します。"),
            ("ko", "현재 시뮬레이션 시간 간격을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the current simulation time.",
        HashMap::from([
            ("en", "Outputs the current simulation time."),
            ("zh", "输出当前仿真时间。"),
            ("de", "Gibt die aktuelle Simulationszeit aus."),
            ("es", "Salta el tiempo de simulación actual."),
            ("fr", "Fournit l'heure de simulation actuelle."),
            ("ja", "現在のシミュレーション時刻を出力します。"),
            ("ko", "현재 시뮬레이션 시간을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the exponential of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the exponential of a scalar input signal."),
            ("zh", "输出标量输入信号的指数值。"),
            (
                "de",
                "Gibt die Exponentialfunktion eines skalaren Eingangssignals aus.",
            ),
            (
                "es",
                "Emite la exponencial de una señal de entrada escalar.",
            ),
            (
                "fr",
                "Produit l'exponentielle d'un signal d'entrée scalaire.",
            ),
            ("ja", "スカラー入力信号の指数を出力します。"),
            ("ko", "스칼라 입력 신호의 지수 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the hyperbolic cosine of a scalar input signal.",
        HashMap::from([
            (
                "en",
                "Outputs the hyperbolic cosine of a scalar input signal.",
            ),
            ("zh", "输出标量输入信号的双曲余弦值。"),
            (
                "de",
                "Gibt den Kosinus hyperbolicus eines skalaren Eingangssignals aus.",
            ),
            (
                "es",
                "Emite el coseno hiperbólico de una señal de entrada escalar.",
            ),
            (
                "fr",
                "Produit le cosinus hyperbolique d'un signal d'entrée scalaire.",
            ),
            ("ja", "スカラー入力信号の双曲線余弦を出力します。"),
            ("ko", "스칼라 입력 신호의 쌍곡선 코사인 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the hyperbolic sine of a scalar input signal.",
        HashMap::from([
            (
                "en",
                "Outputs the hyperbolic sine of a scalar input signal.",
            ),
            ("zh", "输出标量输入信号的双曲正弦值。"),
            (
                "de",
                "Gibt den Sinus hyperbolicus eines skalaren Eingangssignals aus.",
            ),
            (
                "es",
                "Emite el seno hiperbólico de una señal de entrada escalar.",
            ),
            (
                "fr",
                "Produit le sinus hyperbolique d'un signal d'entrée scalaire.",
            ),
            ("ja", "スカラー入力信号の双曲線正弦を出力します。"),
            ("ko", "스칼라 입력 신호의 쌍곡선 사인 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the hyperbolic tangent of a scalar input signal.",
        HashMap::from([
            (
                "en",
                "Outputs the hyperbolic tangent of a scalar input signal.",
            ),
            ("zh", "输出标量输入信号的双曲正切值。"),
            (
                "de",
                "Gibt den Tangens hyperbolicus eines skalaren Eingangssignals aus.",
            ),
            (
                "es",
                "Emite la tangente hiperbólica de una señal de entrada escalar.",
            ),
            (
                "fr",
                "Produit la tangente hyperbolique d'un signal d'entrée scalaire.",
            ),
            ("ja", "スカラー入力信号の双曲線正接を出力します。"),
            ("ko", "스칼라 입력 신호의 쌍곡선 탄젠트 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the inverse cosine of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the inverse cosine of a scalar input signal."),
            ("zh", "输出标量输入信号的反余弦值。"),
            (
                "de",
                "Gibt den Arkuskosinus eines skalaren Eingangssignals aus.",
            ),
            ("es", "Emite el arcocoseno de una señal de entrada escalar."),
            ("fr", "Produit l'arc cosinus d'un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号の逆余弦を出力します。"),
            ("ko", "스칼라 입력 신호의 아크코사인 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the inverse sine of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the inverse sine of a scalar input signal."),
            ("zh", "输出标量输入信号的反正弦值。"),
            (
                "de",
                "Gibt den Arkussinus eines skalaren Eingangssignals aus.",
            ),
            ("es", "Emite el arcoseno de una señal de entrada escalar."),
            ("fr", "Produit l'arc sinus d'un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号の逆正弦を出力します。"),
            ("ko", "스칼라 입력 신호의 아크사인 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the inverse tangent of a scalar input signal.",
        HashMap::from([
            (
                "en",
                "Outputs the inverse tangent of a scalar input signal.",
            ),
            ("zh", "输出标量输入信号的反正切值。"),
            (
                "de",
                "Gibt den Arkustangens eines skalaren Eingangssignals aus.",
            ),
            (
                "es",
                "Emite el arcotangente de una señal de entrada escalar.",
            ),
            (
                "fr",
                "Produit l'arc tangente d'un signal d'entrée scalaire.",
            ),
            ("ja", "スカラー入力信号の逆正接を出力します。"),
            ("ko", "스칼라 입력 신호의 아크탄젠트 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the maximum of all connected input signals.",
        HashMap::from([
            ("en", "Outputs the maximum of all connected input signals."),
            ("zh", "输出所有连接的输入信号中的最大值。"),
            (
                "de",
                "Gibt das Maximum aller angeschlossenen Eingangssignale aus.",
            ),
            (
                "es",
                "Salta el máximo de todas las señales de entrada conectadas.",
            ),
            (
                "fr",
                "Fournit le maximum de tous les signaux d'entrée connectés.",
            ),
            ("ja", "接続されたすべての入力信号の最大値を出力します。"),
            ("ko", "연결된 모든 입력 신호의 최댓값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the minimum of all connected input signals.",
        HashMap::from([
            ("en", "Outputs the minimum of all connected input signals."),
            ("zh", "输出所有连接的输入信号中的最小值。"),
            (
                "de",
                "Gibt das Minimum aller angeschlossenen Eingangssignale aus.",
            ),
            (
                "es",
                "Salta el mínimo de todas las señales de entrada conectadas.",
            ),
            (
                "fr",
                "Fournit le minimum de tous les signaux d'entrée connectés.",
            ),
            ("ja", "接続されたすべての入力信号の最小値を出力します。"),
            ("ko", "연결된 모든 입력 신호의 최솟값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the natural logarithm of a scalar input signal.",
        HashMap::from([
            (
                "en",
                "Outputs the natural logarithm of a scalar input signal.",
            ),
            ("zh", "输出标量输入信号的自然对数。"),
            (
                "de",
                "Gibt den natürlichen Logarithmus eines skalaren Eingangssignals aus.",
            ),
            (
                "es",
                "Emite el logaritmo natural de una señal de entrada escalar.",
            ),
            (
                "fr",
                "Produit le logarithme naturel d'un signal d'entrée scalaire.",
            ),
            ("ja", "スカラー入力信号の自然対数を出力します。"),
            ("ko", "스칼라 입력 신호의 자연로그를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the sign of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the sign of a scalar input signal."),
            ("zh", "输出标量输入信号的符号。"),
            (
                "de",
                "Gibt das Vorzeichen eines skalaren Eingangssignals aus.",
            ),
            ("es", "Emite el signo de una señal de entrada escalar."),
            ("fr", "Produit le signe d'un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号の符号を出力します。"),
            ("ko", "스칼라 입력 신호의 부호를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the sine of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the sine of a scalar input signal."),
            ("zh", "输出标量输入信号的正弦值。"),
            ("de", "Gibt den Sinus eines skalaren Eingangssignals aus."),
            ("es", "Emite el seno de una señal de entrada escalar."),
            ("fr", "Produit le sinus d'un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号の正弦を出力します。"),
            ("ko", "스칼라 입력 신호의 사인 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the square of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the square of a scalar input signal."),
            ("zh", "输出标量输入信号的平方。"),
            ("de", "Gibt das Quadrat eines skalaren Eingangssignals aus."),
            ("es", "Emite el cuadrado de una señal de entrada escalar."),
            ("fr", "Produit le carré d'un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号の二乗を出力します。"),
            ("ko", "스칼라 입력 신호의 제곱을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the square root of a scalar input.",
        HashMap::from([
            ("en", "Outputs the square root of a scalar input."),
            ("zh", "输出标量输入的平方根。"),
            ("de", "Gibt die Quadratwurzel eines skalaren Eingangs aus."),
            ("es", "Salta la raíz cuadrada de una entrada escalar."),
            ("fr", "Fournit la racine carrée d'une entrée scalaire."),
            ("ja", "スカラー入力の平方根を出力します。"),
            ("ko", "스칼라 입력의 제곱근을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the tangent of a scalar input signal.",
        HashMap::from([
            ("en", "Outputs the tangent of a scalar input signal."),
            ("zh", "输出标量输入信号的正切值。"),
            ("de", "Gibt den Tangens eines skalaren Eingangssignals aus."),
            ("es", "Emite la tangente de una señal de entrada escalar."),
            ("fr", "Produit la tangente d'un signal d'entrée scalaire."),
            ("ja", "スカラー入力信号の正接を出力します。"),
            ("ko", "스칼라 입력 신호의 탄젠트 값을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs the two-argument arctangent of two scalar inputs.",
        HashMap::from([
            (
                "en",
                "Outputs the two-argument arctangent of two scalar inputs.",
            ),
            ("zh", "输出两个标量输入的二元反正切值。"),
            (
                "de",
                "Gibt den Zweiargument-Arkustangens zweier skalarer Eingänge aus.",
            ),
            (
                "es",
                "Emite el arcotangente de dos argumentos de dos entradas escalares.",
            ),
            (
                "fr",
                "Produit l'arc tangente à deux arguments de deux entrées scalaires.",
            ),
            ("ja", "2つのスカラー入力の2引数逆正接を出力します。"),
            ("ko", "두 스칼라 입력의 2인수 아크탄젠트를 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs true only when both scalar inputs are true.",
        HashMap::from([
            ("en", "Outputs true only when both scalar inputs are true."),
            ("zh", "仅当两个标量输入均为真时输出真。"),
            (
                "de",
                "Gibt nur dann wahr aus, wenn beide skalaren Eingänge wahr sind.",
            ),
            (
                "es",
                "Salta verdadero solo cuando ambas entradas escalares son verdaderas.",
            ),
            (
                "fr",
                "Fournit vrai seulement quand les deux entrées scalaires sont vraies.",
            ),
            (
                "ja",
                "2つのスカラー入力がどちらも真のときのみ真を出力します。",
            ),
            ("ko", "두 스칼라 입력이 모두 참일 때만 참을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs true when at least one scalar input is true.",
        HashMap::from([
            ("en", "Outputs true when at least one scalar input is true."),
            ("zh", "当至少一个标量输入为真时输出真。"),
            (
                "de",
                "Gibt wahr aus, wenn mindestens ein skalarer Eingang wahr ist.",
            ),
            (
                "es",
                "Salta verdadero cuando al menos una entrada escalar es verdadera.",
            ),
            (
                "fr",
                "Fournit vrai quand au moins une entrée scalaire est vraie.",
            ),
            (
                "ja",
                "少なくとも1つのスカラー入力が真のとき真を出力します。",
            ),
            ("ko", "적어도 하나의 스칼라 입력이 참일 때 참을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs true when exactly one of the two scalar inputs is true.",
        HashMap::from([
            ("en", "Outputs true when exactly one of the two scalar inputs is true."),
            ("zh", "仅当两个标量输入中恰有一个为真时输出真。"),
            ("de", "Gibt wahr aus, wenn genau einer der beiden skalaren Eingänge wahr ist."),
            ("es", "Emite verdadero cuando exactamente una de las dos entradas escalares es verdadera."),
            ("fr", "Produit vrai lorsqu'exactement une des deux entrées scalaires est vraie."),
            ("ja", "2つのスカラー入力のうちちょうど1つが真のとき真を出力します。"),
            ("ko", "두 스칼라 입력 중 정확히 하나만 참일 때 참을 출력합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs true when the first scalar input is greater than the second.",
        HashMap::from([
            (
                "en",
                "Outputs true when the first scalar input is greater than the second.",
            ),
            ("zh", "当第一个标量输入大于第二个时输出真。"),
            (
                "de",
                "Gibt wahr aus, wenn der erste skalare Eingang größer als der zweite ist.",
            ),
            (
                "es",
                "Emite verdadero cuando la primera entrada escalar es mayor que la segunda.",
            ),
            (
                "fr",
                "Produit vrai lorsque la première entrée scalaire est supérieure à la seconde.",
            ),
            (
                "ja",
                "最初のスカラー入力が2番目より大きいとき真を出力します。",
            ),
            (
                "ko",
                "첫 번째 스칼라 입력이 두 번째보다 클 때 참을 출력합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs true when the first scalar input is smaller than the second.",
        HashMap::from([
            (
                "en",
                "Outputs true when the first scalar input is smaller than the second.",
            ),
            ("zh", "当第一个标量输入小于第二个时输出真。"),
            (
                "de",
                "Gibt wahr aus, wenn der erste skalare Eingang kleiner als der zweite ist.",
            ),
            (
                "es",
                "Emite verdadero cuando la primera entrada escalar es menor que la segunda.",
            ),
            (
                "fr",
                "Produit vrai lorsque la première entrée scalaire est inférieure à la seconde.",
            ),
            (
                "ja",
                "最初のスカラー入力が2番目より小さいとき真を出力します。",
            ),
            (
                "ko",
                "첫 번째 스칼라 입력이 두 번째보다 작을 때 참을 출력합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs zero for inputs inside the dead zone and passes other inputs through.",
        HashMap::from([
            (
                "en",
                "Outputs zero for inputs inside the dead zone and passes other inputs through.",
            ),
            ("zh", "对死区内的输入输出零，其他输入直接传递。"),
            (
                "de",
                "Gibt für Eingänge innerhalb der Totzone null aus und lässt andere Eingänge durch.",
            ),
            (
                "es",
                "Salta cero para entradas dentro de la zona muerta y deja pasar las demás.",
            ),
            (
                "fr",
                "Fournit zéro pour les entrées dans la zone morte et laisse passer les autres.",
            ),
            (
                "ja",
                "デッドゾーン内の入力はゼロを出力し、それ以外はそのまま通します。",
            ),
            (
                "ko",
                "데드존 안의 입력은 0을 출력하고 나머지는 그대로 통과시킵니다.",
            ),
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
        "Raises the first scalar input to the power of the second.",
        HashMap::from([
            (
                "en",
                "Raises the first scalar input to the power of the second.",
            ),
            ("zh", "计算第一个标量输入的第二个标量输入次幂。"),
            (
                "de",
                "Potenziert den ersten skalaren Eingang mit dem zweiten.",
            ),
            (
                "es",
                "Eleva la primera entrada escalar a la potencia de la segunda.",
            ),
            (
                "fr",
                "Éleve la première entrée scalaire à la puissance de la seconde.",
            ),
            ("ja", "最初のスカラー入力を2番目の入力でべき乗します。"),
            (
                "ko",
                "첫 번째 스칼라 입력을 두 번째 입력만큼 거듭제곱합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Reference value",
        HashMap::from([
            ("en", "Reference value"),
            ("zh", "参考值"),
            ("de", "Referenzwert"),
            ("es", "Valor de referencia"),
            ("fr", "Valeur de référence"),
            ("ja", "指令値"),
            ("ko", "기준값"),
        ]),
    );
    translation_map.set_translation_key(
        "Reset",
        HashMap::from([
            ("en", "Reset"),
            ("zh", "复位"),
            ("de", "Zurücksetzen"),
            ("es", "Reiniciar"),
            ("fr", "Réinitialisation"),
            ("ja", "リセット"),
            ("ko", "리셋"),
        ]),
    );
    translation_map.set_translation_key(
        "Reset condition",
        HashMap::from([
            ("en", "Reset condition"),
            ("zh", "复位条件"),
            ("de", "Rücksetzbedingung"),
            ("es", "Condición de reinicio"),
            ("fr", "Condition de réinitialisation"),
            ("ja", "リセット条件"),
            ("ko", "리셋 조건"),
        ]),
    );
    translation_map.set_translation_key(
        "Resistance",
        HashMap::from([
            ("en", "Resistance"),
            ("zh", "电阻"),
            ("de", "Widerstand"),
            ("es", "Resistencia"),
            ("fr", "Résistance"),
            ("ja", "抵抗"),
            ("ko", "저항"),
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
        "Rounds a scalar input signal down to the nearest integer.",
        HashMap::from([
            (
                "en",
                "Rounds a scalar input signal down to the nearest integer.",
            ),
            ("zh", "将标量输入信号向下舍入到最接近的整数。"),
            (
                "de",
                "Rundet ein skalares Eingangssignal auf die nächste ganze Zahl ab.",
            ),
            (
                "es",
                "Redondea una señal de entrada escalar hacia abajo al entero más cercano.",
            ),
            (
                "fr",
                "Arrondit un signal d'entrée scalaire à l'entier inférieur.",
            ),
            ("ja", "スカラー入力信号を最も近い整数に切り捨てます。"),
            ("ko", "스칼라 입력 신호를 가장 가까운 정수로 내림합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Rounds a scalar input signal to the nearest integer.",
        HashMap::from([
            ("en", "Rounds a scalar input signal to the nearest integer."),
            ("zh", "将标量输入信号四舍五入到最接近的整数。"),
            (
                "de",
                "Rundet ein skalares Eingangssignal auf die nächste ganze Zahl.",
            ),
            (
                "es",
                "Redondea una señal de entrada escalar al entero más cercano.",
            ),
            (
                "fr",
                "Arrondit un signal d'entrée scalaire à l'entier le plus proche.",
            ),
            ("ja", "スカラー入力信号を最も近い整数に丸めます。"),
            ("ko", "스칼라 입력 신호를 가장 가까운 정수로 반올림합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Rounds a scalar input signal up to the nearest integer.",
        HashMap::from([
            (
                "en",
                "Rounds a scalar input signal up to the nearest integer.",
            ),
            ("zh", "将标量输入信号向上舍入到最接近的整数。"),
            (
                "de",
                "Rundet ein skalares Eingangssignal auf die nächste ganze Zahl auf.",
            ),
            (
                "es",
                "Redondea una señal de entrada escalar hacia arriba al entero más cercano.",
            ),
            (
                "fr",
                "Arrondit un signal d'entrée scalaire à l'entier supérieur.",
            ),
            ("ja", "スカラー入力信号を最も近い整数に切り上げます。"),
            ("ko", "스칼라 입력 신호를 가장 가까운 정수로 올림합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Selects one of four scalar inputs using a route signal.",
        HashMap::from([
            (
                "en",
                "Selects one of four scalar inputs using a route signal.",
            ),
            ("zh", "根据选择信号从四个标量输入中选择一个。"),
            (
                "de",
                "Wählt über ein Auswahlsignal einen von vier skalaren Eingängen aus.",
            ),
            (
                "es",
                "Selecciona una de cuatro entradas escalares mediante una señal de selección.",
            ),
            (
                "fr",
                "Sélectionne l'une des quatre entrées scalaires à l'aide d'un signal de sélection.",
            ),
            ("ja", "選択信号に従って4つのスカラー入力から1つを選びます。"),
            (
                "ko",
                "선택 신호를 사용해 네 스칼라 입력 중 하나를 선택합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Selects one of three scalar inputs using a route signal.",
        HashMap::from([
            (
                "en",
                "Selects one of three scalar inputs using a route signal.",
            ),
            ("zh", "根据选择信号从三个标量输入中选择一个。"),
            (
                "de",
                "Wählt über ein Auswahlsignal einen von drei skalaren Eingängen aus.",
            ),
            (
                "es",
                "Selecciona una de tres entradas escalares mediante una señal de selección.",
            ),
            (
                "fr",
                "Sélectionne l'une des trois entrées scalaires à l'aide d'un signal de sélection.",
            ),
            ("ja", "選択信号に従って3つのスカラー入力から1つを選びます。"),
            (
                "ko",
                "선택 신호를 사용해 세 스칼라 입력 중 하나를 선택합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Selects one of two scalar inputs using a route signal.",
        HashMap::from([
            (
                "en",
                "Selects one of two scalar inputs using a route signal.",
            ),
            ("zh", "根据选择信号从两个标量输入中选择一个。"),
            (
                "de",
                "Wählt über ein Auswahlsignal einen von zwei skalaren Eingängen aus.",
            ),
            (
                "es",
                "Selecciona una de dos entradas escalares mediante una señal de selección.",
            ),
            (
                "fr",
                "Sélectionne l'une des deux entrées scalaires à l'aide d'un signal de sélection.",
            ),
            ("ja", "選択信号に従って2つのスカラー入力から1つを選びます。"),
            (
                "ko",
                "선택 신호를 사용해 두 스칼라 입력 중 하나를 선택합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "S^0 denominator coefficient",
        HashMap::from([
            ("en", "S^0 denominator coefficient"),
            ("zh", "S^0 分母系数"),
            ("de", "Koeffizient im Nenner S^0"),
            ("es", "Coeficiente del denominador S^0"),
            ("fr", "Coefficient du dénominateur S^0"),
            ("ja", "S^0 分母係数"),
            ("ko", "S^0 분모 계수"),
        ]),
    );
    translation_map.set_translation_key(
        "S^0 numerator coefficient",
        HashMap::from([
            ("en", "S^0 numerator coefficient"),
            ("zh", "S^0 分子系数"),
            ("de", "Koeffizient im Zähler S^0"),
            ("es", "Coeficiente del numerador S^0"),
            ("fr", "Coefficient du numérateur S^0"),
            ("ja", "S^0 分子係数"),
            ("ko", "S^0 분자 계수"),
        ]),
    );
    translation_map.set_translation_key(
        "S^1 denominator coefficient",
        HashMap::from([
            ("en", "S^1 denominator coefficient"),
            ("zh", "S^1 分母系数"),
            ("de", "Koeffizient im Nenner S^1"),
            ("es", "Coeficiente del denominador S^1"),
            ("fr", "Coefficient du dénominateur S^1"),
            ("ja", "S^1 分母係数"),
            ("ko", "S^1 분모 계수"),
        ]),
    );
    translation_map.set_translation_key(
        "S^1 numerator coefficient",
        HashMap::from([
            ("en", "S^1 numerator coefficient"),
            ("zh", "S^1 分子系数"),
            ("de", "Koeffizient im Zähler S^1"),
            ("es", "Coeficiente del numerador S^1"),
            ("fr", "Coefficient du numérateur S^1"),
            ("ja", "S^1 分子係数"),
            ("ko", "S^1 분자 계수"),
        ]),
    );
    translation_map.set_translation_key(
        "S^2 denominator coefficient",
        HashMap::from([
            ("en", "S^2 denominator coefficient"),
            ("zh", "S^2 分母系数"),
            ("de", "Koeffizient im Nenner S^2"),
            ("es", "Coeficiente del denominador S^2"),
            ("fr", "Coefficient du dénominateur S^2"),
            ("ja", "S^2 分母係数"),
            ("ko", "S^2 분모 계수"),
        ]),
    );
    translation_map.set_translation_key(
        "S^2 numerator coefficient",
        HashMap::from([
            ("en", "S^2 numerator coefficient"),
            ("zh", "S^2 分子系数"),
            ("de", "Koeffizient im Zähler S^2"),
            ("es", "Coeficiente del numerador S^2"),
            ("fr", "Coefficient du numérateur S^2"),
            ("ja", "S^2 分子係数"),
            ("ko", "S^2 분자 계수"),
        ]),
    );
    translation_map.set_translation_key(
        "Sample period",
        HashMap::from([
            ("en", "Sample period"),
            ("zh", "采样周期"),
            ("de", "Abtastperiode"),
            ("es", "Período de muestreo"),
            ("fr", "Période d'échantillonnage"),
            ("ja", "サンプリング周期"),
            ("ko", "샘플링 주기"),
        ]),
    );
    translation_map.set_translation_key(
        "Samples a scalar input signal at a configured sampling period and holds the value.",
        HashMap::from([
            ("en", "Samples a scalar input signal at a configured sampling period and holds the value."),
            ("zh", "按配置的采样周期对标量输入信号采样并保持。"),
            ("de", "Tastet ein skalares Eingangssignal mit konfigurierter Abtastperiode ab und hält den Wert."),
            ("es", "Muestrea una señal de entrada escalar con un período configurado y mantiene el valor."),
            ("fr", "Échantillonne un signal d'entrée scalaire à une période configurée et maintient la valeur."),
            ("ja", "設定されたサンプリング周期でスカラー入力をサンプルし保持します。"),
            ("ko", "설정된 샘플링 주기로 스칼라 입력 신호를 샘플링하고 값을 유지합니다."),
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
        "Second input",
        HashMap::from([
            ("en", "Second input"),
            ("zh", "第二输入"),
            ("de", "Zweiter Eingang"),
            ("es", "Segunda entrada"),
            ("fr", "Seconde entrée"),
            ("ja", "第2入力"),
            ("ko", "두 번째 입력"),
        ]),
    );
    translation_map.set_translation_key(
        "Selected input",
        HashMap::from([
            ("en", "Selected input"),
            ("zh", "所选输入"),
            ("de", "Ausgewählter Eingang"),
            ("es", "Entrada seleccionada"),
            ("fr", "Entrée sélectionnée"),
            ("ja", "選択された入力"),
            ("ko", "선택된 입력"),
        ]),
    );
    translation_map.set_translation_key(
        "Selection threshold",
        HashMap::from([
            ("en", "Selection threshold"),
            ("zh", "选择阈值"),
            ("de", "Auswahlschwelle"),
            ("es", "Umbral de selección"),
            ("fr", "Seuil de sélection"),
            ("ja", "選択しきい値"),
            ("ko", "선택 임계값"),
        ]),
    );
    translation_map.set_translation_key(
        "Set",
        HashMap::from([
            ("en", "Set"),
            ("zh", "置位"),
            ("de", "Setzen"),
            ("es", "Activar"),
            ("fr", "Mise à un"),
            ("ja", "セット"),
            ("ko", "셋"),
        ]),
    );
    translation_map.set_translation_key(
        "Set condition",
        HashMap::from([
            ("en", "Set condition"),
            ("zh", "置位条件"),
            ("de", "Setzbedingung"),
            ("es", "Condición de activación"),
            ("fr", "Condition de mise à un"),
            ("ja", "セット条件"),
            ("ko", "셋 조건"),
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
        "Standard deviation",
        HashMap::from([
            ("en", "Standard deviation"),
            ("zh", "标准差"),
            ("de", "Standardabweichung"),
            ("es", "Desviación estándar"),
            ("fr", "Écart type"),
            ("ja", "標準偏差"),
            ("ko", "표준 편차"),
        ]),
    );
    translation_map.set_translation_key(
        "Start time",
        HashMap::from([
            ("en", "Start time"),
            ("zh", "开始时间"),
            ("de", "Startzeit"),
            ("es", "Tiempo de inicio"),
            ("fr", "Instant de début"),
            ("ja", "開始時刻"),
            ("ko", "시작 시각"),
        ]),
    );
    translation_map.set_translation_key(
        "State",
        HashMap::from([
            ("en", "State"),
            ("zh", "状态"),
            ("de", "Zustand"),
            ("es", "Estado"),
            ("fr", "État"),
            ("ja", "状態"),
            ("ko", "상태"),
        ]),
    );
    translation_map.set_translation_key(
        "State of charge",
        HashMap::from([
            ("en", "State of charge"),
            ("zh", "荷电状态"),
            ("de", "Ladezustand"),
            ("es", "Estado de carga"),
            ("fr", "État de charge"),
            ("ja", "充電状態"),
            ("ko", "충전 상태"),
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
        "Step height",
        HashMap::from([
            ("en", "Step height"),
            ("zh", "步高"),
            ("de", "Stufenhöhe"),
            ("es", "Altura del escalón"),
            ("fr", "Hauteur de marche"),
            ("ja", "ステップ高さ"),
            ("ko", "스텝 높이"),
        ]),
    );
    translation_map.set_translation_key(
        "Step period",
        HashMap::from([
            ("en", "Step period"),
            ("zh", "步进周期"),
            ("de", "Stufenperiode"),
            ("es", "Período de escalón"),
            ("fr", "Période de marche"),
            ("ja", "ステップ周期"),
            ("ko", "스텝 주기"),
        ]),
    );
    translation_map.set_translation_key(
        "Step time",
        HashMap::from([
            ("en", "Step time"),
            ("zh", "阶跃时间"),
            ("de", "Zeitpunkt der Stufe"),
            ("es", "Tiempo del escalón"),
            ("fr", "Instant du marche"),
            ("ja", "ステップ時刻"),
            ("ko", "계단 시각"),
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
        "Stop time",
        HashMap::from([
            ("en", "Stop time"),
            ("zh", "停止时间"),
            ("de", "Stoppzeit"),
            ("es", "Tiempo de finalización"),
            ("fr", "Instant de fin"),
            ("ja", "停止時刻"),
            ("ko", "종료 시각"),
        ]),
    );
    translation_map.set_translation_key(
        "Subtract inputs",
        HashMap::from([
            ("en", "Subtract inputs"),
            ("zh", "相减输入"),
            ("de", "Subtraktionseingänge"),
            ("es", "Entradas de sustracción"),
            ("fr", "Entrées de soustraction"),
            ("ja", "減算入力"),
            ("ko", "뺄셈 입력"),
        ]),
    );
    translation_map.set_translation_key(
        "Sum inputs",
        HashMap::from([
            ("en", "Sum inputs"),
            ("zh", "求和输入"),
            ("de", "Summeneingänge"),
            ("es", "Entradas de suma"),
            ("fr", "Entrées de somme"),
            ("ja", "合計入力"),
            ("ko", "합 입력"),
        ]),
    );
    translation_map.set_translation_key(
        "Sums all connected input signals.",
        HashMap::from([
            ("en", "Sums all connected input signals."),
            ("zh", "对所有连接的输入信号求和。"),
            ("de", "Summiert alle angeschlossenen Eingangssignale."),
            ("es", "Suma todas las señales de entrada conectadas."),
            ("fr", "Additionne tous les signaux d'entrée connectés."),
            ("ja", "接続されたすべての入力信号を合計します。"),
            ("ko", "연결된 모든 입력 신호의 합을 구합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "The electric reference potential.",
        HashMap::from([
            ("en", "The electric reference potential."),
            ("zh", "电气参考电位。"),
            ("de", "Das elektrische Bezugspotenzial."),
            ("es", "La referencia de potencial eléctrico."),
            ("fr", "Le potentiel de référence électrique."),
            ("ja", "電気参照電位。"),
            ("ko", "전기 기준 전위."),
        ]),
    );
    translation_map.set_translation_key(
        "Threshold between inputs 1 and 2",
        HashMap::from([
            ("en", "Threshold between inputs 1 and 2"),
            ("zh", "输入 1 与 2 之间的阈值"),
            ("de", "Schwelle zwischen Eingang 1 und 2"),
            ("es", "Umbral entre las entradas 1 y 2"),
            ("fr", "Seuil entre les entrées 1 et 2"),
            ("ja", "入力 1 と 2 の間のしきい値"),
            ("ko", "입력 1과 2 사이의 임계값"),
        ]),
    );
    translation_map.set_translation_key(
        "Threshold between inputs 2 and 3",
        HashMap::from([
            ("en", "Threshold between inputs 2 and 3"),
            ("zh", "输入 2 与 3 之间的阈值"),
            ("de", "Schwelle zwischen Eingang 2 und 3"),
            ("es", "Umbral entre las entradas 2 y 3"),
            ("fr", "Seuil entre les entrées 2 et 3"),
            ("ja", "入力 2 と 3 の間のしきい値"),
            ("ko", "입력 2와 3 사이의 임계값"),
        ]),
    );
    translation_map.set_translation_key(
        "Threshold between inputs 3 and 4",
        HashMap::from([
            ("en", "Threshold between inputs 3 and 4"),
            ("zh", "输入 3 与 4 之间的阈值"),
            ("de", "Schwelle zwischen Eingang 3 und 4"),
            ("es", "Umbral entre las entradas 3 y 4"),
            ("fr", "Seuil entre les entrées 3 et 4"),
            ("ja", "入力 3 と 4 の間のしきい値"),
            ("ko", "입력 3과 4 사이의 임계값"),
        ]),
    );
    translation_map.set_translation_key(
        "Time constant",
        HashMap::from([
            ("en", "Time constant"),
            ("zh", "时间常数"),
            ("de", "Zeitkonstante"),
            ("es", "Constante de tiempo"),
            ("fr", "Constante de temps"),
            ("ja", "時定数"),
            ("ko", "시정수"),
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
        "True",
        HashMap::from([
            ("en", "True"),
            ("zh", "真"),
            ("de", "Wahr"),
            ("es", "Verdadero"),
            ("fr", "Vrai"),
            ("ja", "真"),
            ("ko", "참"),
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
        "Upper limit",
        HashMap::from([
            ("en", "Upper limit"),
            ("zh", "上限"),
            ("de", "Obere Grenze"),
            ("es", "Límite superior"),
            ("fr", "Limite supérieure"),
            ("ja", "上限値"),
            ("ko", "상한"),
        ]),
    );
    translation_map.set_translation_key(
        "Upper threshold",
        HashMap::from([
            ("en", "Upper threshold"),
            ("zh", "上阈值"),
            ("de", "Oberer Schwellenwert"),
            ("es", "Umbral superior"),
            ("fr", "Seuil supérieur"),
            ("ja", "上限しきい値"),
            ("ko", "상한 임계값"),
        ]),
    );
    translation_map.set_translation_key(
        "Value",
        HashMap::from([
            ("en", "Value"),
            ("zh", "值"),
            ("de", "Wert"),
            ("es", "Valor"),
            ("fr", "Valeur"),
            ("ja", "値"),
            ("ko", "값"),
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
    translation_map.set_translation_key(
        "Voltage",
        HashMap::from([
            ("en", "Voltage"),
            ("zh", "电压"),
            ("de", "Spannung"),
            ("es", "Tensión"),
            ("fr", "Tension"),
            ("ja", "電圧"),
            ("ko", "전압"),
        ]),
    );
    translation_map.set_translation_key(
        "X",
        HashMap::from([
            ("en", "X"),
            ("zh", "X"),
            ("de", "X"),
            ("es", "X"),
            ("fr", "X"),
            ("ja", "X"),
            ("ko", "X"),
        ]),
    );
    translation_map.set_translation_key(
        "Y",
        HashMap::from([
            ("en", "Y"),
            ("zh", "Y"),
            ("de", "Y"),
            ("es", "Y"),
            ("fr", "Y"),
            ("ja", "Y"),
            ("ko", "Y"),
        ]),
    );
    translation_map.set_translation_key(
        "Z",
        HashMap::from([
            ("en", "Z"),
            ("zh", "Z"),
            ("de", "Z"),
            ("es", "Z"),
            ("fr", "Z"),
            ("ja", "Z"),
            ("ko", "Z"),
        ]),
    );
}
