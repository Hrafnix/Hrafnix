//! Built-in component, parameter, and port descriptions use English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for built-in component, parameter, and port descriptions.
#[allow(clippy::too_many_lines)] // Flat catalog table; grows with the built-in component set.
pub(super) fn add_descriptions_translation_map(translation_map: &mut SharedStringTranslationMap) {
    for operator in ["<", "<=", ">", ">="] {
        translation_map.set_translation_key(
            operator,
            HashMap::from([
                ("en", operator),
                ("zh", operator),
                ("de", operator),
                ("es", operator),
                ("fr", operator),
                ("ja", operator),
                ("ko", operator),
            ]),
        );
    }
    translation_map.set_translation_key(
        "A Petri-net activity diagram action state with a scalar state output.",
        HashMap::from([
            ("en", "A Petri-net activity diagram action state with a scalar state output."),
            ("zh", "带有标量状态输出的Petri网活动图动作状态。"),
            ("de", "Ein Petrinetz-Aktivitätsdiagramm-Aktionszustand mit skalarem Zustandsausgang."),
            ("es", "Un estado de acción de diagrama de actividades de red de Petri con salida de estado escalar."),
            ("fr", "Un état d'action de diagramme d'activité de réseau de Petri avec une sortie d'état scalaire."),
            ("ja", "スカラー状態出力を持つペトリネットアクティビティ図のアクション状態。"),
            ("ko", "스칼라 상태 출력을 가진 페트리 넷 활동 다이어그램 동작 상태."),
        ]),
    );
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
        "A check valve that can be opened in reverse flow by a hydraulic pilot signal.",
        HashMap::from([
            ("en", "A check valve that can be opened in reverse flow by a hydraulic pilot signal."),
            ("zh", "可通过液压先导信号反向开启的单向阀。"),
            ("de", "Ein Rückschlagventil, das durch ein hydraulisches Steuersignal in Gegenrichtung geöffnet werden kann."),
            ("es", "Una válvula antirretorno que puede abrirse en flujo inverso mediante una señal piloto hidráulica."),
            ("fr", "Un clapet anti-retour pouvant être ouvert en sens inverse par un signal pilote hydraulique."),
            ("ja", "油圧パイロット信号によって逆流方向にも開ける逆止弁。"),
            ("ko", "유압 파일럿 신호로 역류 방향으로 열 수 있는 체크 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A check valve that opens only when the differential pressure exceeds the cracking pressure.",
        HashMap::from([
            ("en", "A check valve that opens only when the differential pressure exceeds the cracking pressure."),
            ("zh", "仅在压差超过开启压力时打开的单向阀。"),
            ("de", "Ein Rückschlagventil, das erst öffnet, wenn der Differenzdruck den Öffnungsdruck überschreitet."),
            ("es", "Una válvula antirretorno que solo se abre cuando la presión diferencial supera la presión de apertura."),
            ("fr", "Un clapet anti-retour qui s'ouvre uniquement lorsque la pression différentielle dépasse la pression d'ouverture."),
            ("ja", "差圧がクラッキング圧を超えたときのみ開く逆止弁。"),
            ("ko", "차압이 개방 압력을 초과할 때만 열리는 체크 밸브."),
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
        "A fixed-displacement motor converting hydraulic power to rotational mechanical power.",
        HashMap::from([
            ("en", "A fixed-displacement motor converting hydraulic power to rotational mechanical power."),
            ("zh", "将液压功率转换为旋转机械功率的定量马达。"),
            ("de", "Ein Motor mit fester Verdrängung, der Hydraulikleistung in rotatorische mechanische Leistung umwandelt."),
            ("es", "Un motor de desplazamiento fijo que convierte la potencia hidráulica en potencia mecánica rotacional."),
            ("fr", "Un moteur à cylindrée fixe convertissant la puissance hydraulique en puissance mécanique rotative."),
            ("ja", "油圧動力を回転動力に変換する固定変位モータ。"),
            ("ko", "유압 동력을 회전 동력으로 변환하는 고정 배량 모터."),
        ]),
    );
    translation_map.set_translation_key(
        "A fixed-displacement pump driven at a configured angular velocity.",
        HashMap::from([
            ("en", "A fixed-displacement pump driven at a configured angular velocity."),
            ("zh", "以配置角速度驱动的定量泵。"),
            ("de", "Eine Pumpe mit fester Verdrängung, die mit konfigurierter Winkelgeschwindigkeit betrieben wird."),
            ("es", "Una bomba de desplazamiento fijo accionada a una velocidad angular configurada."),
            ("fr", "Une pompe à cylindrée fixe entraînée à une vitesse angulaire configurée."),
            ("ja", "設定された角速度で駆動される固定変位ポンプ。"),
            ("ko", "설정된 각속도로 구동되는 고정 배량 펌프."),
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
        "A four-port, three-position hydraulic valve with a load-sensing port.",
        HashMap::from([
            (
                "en",
                "A four-port, three-position hydraulic valve with a load-sensing port.",
            ),
            ("zh", "带负载敏感口的三位四通液压阀。"),
            ("de", "Ein 4/3-Hydraulikventil mit Load-Sensing-Anschluss."),
            (
                "es",
                "Una válvula hidráulica 4/3 con puerto de detección de carga.",
            ),
            (
                "fr",
                "Une vanne hydraulique 4/3 avec orifice de détection de charge.",
            ),
            ("ja", "ロードセンシングポートを備えた4ポート3位置油圧弁。"),
            ("ko", "부하 감지 포트를 갖춘 4포트 3위치 유압 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A four-port, three-position proportional hydraulic flow control valve.",
        HashMap::from([
            (
                "en",
                "A four-port, three-position proportional hydraulic flow control valve.",
            ),
            ("zh", "三位四通比例液压流量控制阀。"),
            ("de", "Ein proportionales 4/3-Hydraulikstromregelventil."),
            (
                "es",
                "Una válvula proporcional hidráulica de cuatro puertos y tres posiciones.",
            ),
            (
                "fr",
                "Une vanne proportionnelle hydraulique à quatre orifices et trois positions.",
            ),
            ("ja", "4ポート3位置の比例油圧流量制御弁。"),
            ("ko", "4포트 3위치 비례 유압 유량 제어 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A four-port, two-position hydraulic directional valve.",
        HashMap::from([
            (
                "en",
                "A four-port, two-position hydraulic directional valve.",
            ),
            ("zh", "二位四通液压换向阀。"),
            ("de", "Ein hydraulisches 4/2-Wegeventil."),
            (
                "es",
                "Una válvula direccional hidráulica de cuatro puertos y dos posiciones.",
            ),
            (
                "fr",
                "Un distributeur hydraulique à quatre orifices et deux positions.",
            ),
            ("ja", "4ポート2位置の油圧方向制御弁。"),
            ("ko", "4포트 2위치 유압 방향 제어 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A four-port, two-position proportional hydraulic flow control valve.",
        HashMap::from([
            (
                "en",
                "A four-port, two-position proportional hydraulic flow control valve.",
            ),
            ("zh", "二位四通比例液压流量控制阀。"),
            ("de", "Ein proportionales 4/2-Hydraulikstromregelventil."),
            (
                "es",
                "Una válvula proporcional hidráulica de cuatro puertos y dos posiciones.",
            ),
            (
                "fr",
                "Une vanne proportionnelle hydraulique à quatre orifices et deux positions.",
            ),
            ("ja", "4ポート2位置の比例油圧流量制御弁。"),
            ("ko", "4포트 2위치 비례 유압 유량 제어 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A gas-charged hydraulic accumulator storing pressurized fluid energy.",
        HashMap::from([
            ("en", "A gas-charged hydraulic accumulator storing pressurized fluid energy."),
            ("zh", "储存加压流体能量的充气式液压蓄能器。"),
            ("de", "Ein gasgeladener Hydraulikspeicher zur Speicherung von Druckenergie."),
            ("es", "Un acumulador hidráulico cargado con gas que almacena energía de fluido presurizado."),
            ("fr", "Un accumulateur hydraulique chargé en gaz stockant l'énergie du fluide sous pression."),
            ("ja", "加圧流体エネルギーを蓄えるガス封入式油圧アキュムレータ。"),
            ("ko", "가압 유체 에너지를 저장하는 가스 충전식 유압 어큐뮬레이터."),
        ]),
    );
    translation_map.set_translation_key(
        "A gas-charged hydraulic accumulator with a moving piston.",
        HashMap::from([
            (
                "en",
                "A gas-charged hydraulic accumulator with a moving piston.",
            ),
            ("zh", "带活动活塞的充气式液压蓄能器。"),
            (
                "de",
                "Ein gasgeladener Hydraulikspeicher mit beweglichem Kolben.",
            ),
            (
                "es",
                "Un acumulador hidráulico cargado con gas con pistón móvil.",
            ),
            (
                "fr",
                "Un accumulateur hydraulique chargé en gaz à piston mobile.",
            ),
            ("ja", "可動ピストンを備えたガス封入式油圧アキュムレータ。"),
            ("ko", "이동식 피스톤이 있는 가스 충전식 유압 어큐뮬레이터."),
        ]),
    );
    translation_map.set_translation_key(
        "A hydraulic cylinder with equal piston areas in both chambers.",
        HashMap::from([
            (
                "en",
                "A hydraulic cylinder with equal piston areas in both chambers.",
            ),
            ("zh", "两腔活塞面积相等的液压缸。"),
            (
                "de",
                "Ein Hydraulikzylinder mit gleichen Kolbenflächen in beiden Kammern.",
            ),
            (
                "es",
                "Un cilindro hidráulico con áreas de pistón iguales en ambas cámaras.",
            ),
            (
                "fr",
                "Un vérin hydraulique à surfaces de piston égales dans les deux chambres.",
            ),
            ("ja", "両室のピストン面積が等しい油圧シリンダ。"),
            ("ko", "양쪽 챔버의 피스톤 면적이 동일한 유압 실린더."),
        ]),
    );
    translation_map.set_translation_key(
        "A hydraulic cylinder with two chambers and a mechanical rod attachment.",
        HashMap::from([
            (
                "en",
                "A hydraulic cylinder with two chambers and a mechanical rod attachment.",
            ),
            ("zh", "具有两个油腔和机械杆连接点的液压缸。"),
            (
                "de",
                "Ein Hydraulikzylinder mit zwei Kammern und einem mechanischen Stangenanschluss.",
            ),
            (
                "es",
                "Un cilindro hidráulico con dos cámaras y una conexión de varilla mecánica.",
            ),
            (
                "fr",
                "Un vérin hydraulique avec deux chambres et une connexion de tige mécanique.",
            ),
            ("ja", "2つの油室と機械的ロッド接続点を持つ油圧シリンダ。"),
            ("ko", "두 유압 실과 기계적 로드 연결점을 가진 유압 실린더."),
        ]),
    );
    translation_map.set_translation_key(
        "A hydraulic hose with fluid properties and wall viscosity.",
        HashMap::from([
            (
                "en",
                "A hydraulic hose with fluid properties and wall viscosity.",
            ),
            ("zh", "具有流体属性和壁面粘度的液压软管。"),
            (
                "de",
                "Ein Hydraulikschlauch mit Fluid-Eigenschaften und Wandviskosität.",
            ),
            (
                "es",
                "Una manguera hidráulica con propiedades del fluido y viscosidad de pared.",
            ),
            (
                "fr",
                "Un tuyau hydraulique avec propriétés du fluide et viscosité de paroi.",
            ),
            ("ja", "流体物性と壁面粘度を持つ油圧ホース。"),
            ("ko", "유체 특성과 벽 점성을 가진 유압 호스."),
        ]),
    );
    translation_map.set_translation_key(
        "A hydraulic tank at a configured pressure.",
        HashMap::from([
            ("en", "A hydraulic tank at a configured pressure."),
            ("zh", "处于配置压力的液压油箱。"),
            ("de", "Ein Ölbehälter mit konfiguriertem Druck."),
            ("es", "Un depósito hidráulico a una presión configurada."),
            ("fr", "Un réservoir hydraulique à une pression configurée."),
            ("ja", "設定された圧力にある油圧タンク。"),
            ("ko", "설정된 압력의 유압 탱크."),
        ]),
    );
    translation_map.set_translation_key(
        "A hydraulic volume with compressibility and numerical damping.",
        HashMap::from([
            (
                "en",
                "A hydraulic volume with compressibility and numerical damping.",
            ),
            ("zh", "具有压缩性和数值阻尼的液压容腔。"),
            (
                "de",
                "Ein Hydraulikvolumen mit Kompressibilität und numerischer Dämpfung.",
            ),
            (
                "es",
                "Un volumen hidráulico con compresibilidad y amortiguación numérica.",
            ),
            (
                "fr",
                "Un volume hydraulique avec compressibilité et amortissement numérique.",
            ),
            ("ja", "圧縮性と数値減衰を持つ油圧容積。"),
            ("ko", "압축성과 수치 감쇠를 가진 유압 체적."),
        ]),
    );
    translation_map.set_translation_key(
        "A hydrodynamic centrifugal pump driven at a configured angular velocity.",
        HashMap::from([
            ("en", "A hydrodynamic centrifugal pump driven at a configured angular velocity."),
            ("zh", "以配置角速度驱动的流体动力离心泵。"),
            ("de", "Eine hydrodynamische Kreiselpumpe, betrieben mit konfigurierter Winkelgeschwindigkeit."),
            ("es", "Una bomba centrífuga hidrodinámica accionada a una velocidad angular configurada."),
            ("fr", "Une pompe centrifuge hydrodynamique entraînée à une vitesse angulaire configurée."),
            ("ja", "設定された角速度で駆動される流体力学式遠心ポンプ。"),
            ("ko", "설정된 각속도로 구동되는 유체동역학 원심 펌프."),
        ]),
    );
    translation_map.set_translation_key(
        "A laminar flow restrictor with a pressure-flow coefficient.",
        HashMap::from([
            (
                "en",
                "A laminar flow restrictor with a pressure-flow coefficient.",
            ),
            ("zh", "具有压力-流量系数的层流节流器。"),
            (
                "de",
                "Ein laminarer Strömungswiderstand mit Druck-Fluss-Koeffizient.",
            ),
            (
                "es",
                "Un restricción de flujo laminar con un coeficiente presión-flujo.",
            ),
            (
                "fr",
                "Un restricteur d'écoulement laminaire avec un coefficient pression-débit.",
            ),
            ("ja", "圧力-流量係数を持つ層流制限器。"),
            ("ko", "압력-유량 계수를 가진 층류 유량 제한기."),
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
        "A multi-port Petri-net activity diagram action state with a scalar state output.",
        HashMap::from([
            (
                "en",
                "A multi-port Petri-net activity diagram action state with a scalar state output.",
            ),
            ("zh", "带有标量状态输出的多端口Petri网活动图动作状态。"),
            (
                "de",
                "Ein Mehrport-Petrinetz-Aktionszustand mit skalarem Zustandsausgang.",
            ),
            (
                "es",
                "Un estado de acción de red de Petri multipuerto con salida de estado escalar.",
            ),
            (
                "fr",
                "Un état d'action de réseau de Petri multiport avec une sortie d'état scalaire.",
            ),
            (
                "ja",
                "スカラー状態出力を持つマルチポートペトリネットアクション状態。",
            ),
            (
                "ko",
                "스칼라 상태 출력을 가진 다중 포트 페트리 넷 동작 상태.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "A multi-port Petri-net final state reporting whether termination has been reached.",
        HashMap::from([
            ("en", "A multi-port Petri-net final state reporting whether termination has been reached."),
            ("zh", "报告是否已到达终止状态的多端口Petri网终止节点。"),
            ("de", "Ein Mehrport-Petrinetz-Endzustand, der meldet, ob das Ende erreicht wurde."),
            ("es", "Un estado final de red de Petri multipuerto que informa si se alcanzó la terminación."),
            ("fr", "Un état final de réseau de Petri multiport indiquant si la terminaison est atteinte."),
            ("ja", "終了に到達したかを報告するマルチポートペトリネット終了状態。"),
            ("ko", "종료에 도달했는지 보고하는 다중 포트 페트리 넷 종료 상태."),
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
        "A multi-port hydraulic volume with compressibility and numerical damping.",
        HashMap::from([
            (
                "en",
                "A multi-port hydraulic volume with compressibility and numerical damping.",
            ),
            ("zh", "具有可压缩性和数值阻尼的多端口液压容腔。"),
            (
                "de",
                "Ein Mehrport-Hydraulikvolumen mit Kompressibilität und numerischer Dämpfung.",
            ),
            (
                "es",
                "Un volumen hidráulico multipuerto con compresibilidad y amortiguación numérica.",
            ),
            (
                "fr",
                "Un volume hydraulique multiport avec compressibilité et amortissement numérique.",
            ),
            ("ja", "圧縮性と数値減衰を持つマルチポート油圧容積。"),
            ("ko", "압축성과 수치 감쇠를 가진 다중 포트 유압 체적."),
        ]),
    );
    translation_map.set_translation_key(
        "A pneumatic machine converting between pneumatic and rotational mechanical power.",
        HashMap::from([
            ("en", "A pneumatic machine converting between pneumatic and rotational mechanical power."),
            ("zh", "在气动功率和旋转机械功率之间转换的气动机械。"),
            ("de", "Eine pneumatische Maschine, die zwischen pneumatischer und rotatorischer mechanischer Leistung umwandelt."),
            ("es", "Una máquina neumática que convierte entre potencia neumática y potencia mecánica rotacional."),
            ("fr", "Une machine pneumatique convertissant entre puissance pneumatique et puissance mécanique rotative."),
            ("ja", "空気圧動力と回転動力を変換する空気圧機械。"),
            ("ko", "공기압 동력과 회전 동력을 변환하는 공기압 기계."),
        ]),
    );
    translation_map.set_translation_key(
        "A pneumatic orifice with area, discharge coefficient, and gas properties.",
        HashMap::from([
            ("en", "A pneumatic orifice with area, discharge coefficient, and gas properties."),
            ("zh", "具有面积、流量系数和气体属性的气动孔口。"),
            ("de", "Eine pneumatische Blende mit Fläche, Flossbeiwert und Gas-Eigenschaften."),
            ("es", "Un orificio neumático con área, coeficiente de descarga y propiedades del gas."),
            ("fr", "Un orifice pneumatique avec surface, coefficient de décharge et propriétés du gaz."),
            ("ja", "面積、流量係数、気体物性を持つ空気圧オリフィス。"),
            ("ko", "면적, 유량 계수, 기체 특성을 가진 공기압 오리피스."),
        ]),
    );
    translation_map.set_translation_key(
        "A pneumatic volume with gas properties and heat conduction.",
        HashMap::from([
            (
                "en",
                "A pneumatic volume with gas properties and heat conduction.",
            ),
            ("zh", "具有气体属性和热传导的气动容腔。"),
            (
                "de",
                "Ein pneumatisches Volumen mit Gas-Eigenschaften und Wärmeleitung.",
            ),
            (
                "es",
                "Un volumen neumático con propiedades del gas y conducción de calor.",
            ),
            (
                "fr",
                "Un volume pneumatique avec propriétés du gaz et conduction de chaleur.",
            ),
            ("ja", "気体物性と熱伝導を持つ空気圧容積。"),
            ("ko", "기체 특성과 열전도를 가진 공기압 체적."),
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
        "A six-port, three-position open-center hydraulic directional valve.",
        HashMap::from([
            ("en", "A six-port, three-position open-center hydraulic directional valve."),
            ("zh", "六口三位中开式液压换向阀。"),
            ("de", "Ein hydraulisches 6/3-Open-Center-Wegeventil."),
            ("es", "Una válvula direccional hidráulica de centro abierto de seis puertos y tres posiciones."),
            ("fr", "Un distributeur hydraulique à centre ouvert à six orifices et trois positions."),
            ("ja", "6ポート3位置のオープンセンタ油圧方向制御弁。"),
            ("ko", "6포트 3위치 오픈 센터 유압 방향 제어 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A spring-loaded hydraulic cartridge poppet valve with a control port.",
        HashMap::from([
            ("en", "A spring-loaded hydraulic cartridge poppet valve with a control port."),
            ("zh", "带控制口的弹簧加载液压插装锥阀。"),
            ("de", "Ein federbelastetes hydraulisches Einbausitzventil mit Steueranschluss."),
            ("es", "Una válvula de asiento hidráulica de cartucho accionada por resorte con puerto de control."),
            ("fr", "Une valve hydraulique à clapet cartouche chargée par ressort avec orifice de commande."),
            ("ja", "制御ポートを備えたばね負荷油圧カートリッジポペット弁。"),
            ("ko", "제어 포트가 있는 스프링 부하 유압 카트리지 포핏 밸브."),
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
        "A three-port, three-position proportional hydraulic flow control valve.",
        HashMap::from([
            (
                "en",
                "A three-port, three-position proportional hydraulic flow control valve.",
            ),
            ("zh", "三位三通比例液压流量控制阀。"),
            ("de", "Ein proportionales 3/3-Hydraulikstromregelventil."),
            (
                "es",
                "Una válvula proporcional hidráulica de tres puertos y tres posiciones.",
            ),
            (
                "fr",
                "Une vanne proportionnelle hydraulique à trois orifices et trois positions.",
            ),
            ("ja", "3ポート3位置の比例油圧流量制御弁。"),
            ("ko", "3포트 3위치 비례 유압 유량 제어 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A three-port, two-position hydraulic directional valve.",
        HashMap::from([
            (
                "en",
                "A three-port, two-position hydraulic directional valve.",
            ),
            ("zh", "二位三通液压换向阀。"),
            ("de", "Ein hydraulisches 3/2-Wegeventil."),
            (
                "es",
                "Una válvula direccional hidráulica de tres puertos y dos posiciones.",
            ),
            (
                "fr",
                "Un distributeur hydraulique à trois orifices et deux positions.",
            ),
            ("ja", "3ポート2位置の油圧方向制御弁。"),
            ("ko", "3포트 2위치 유압 방향 제어 밸브."),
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
        "A turbulent flow restrictor defined by area, discharge coefficient, and oil density.",
        HashMap::from([
            ("en", "A turbulent flow restrictor defined by area, discharge coefficient, and oil density."),
            ("zh", "由面积、流量系数和油液密度定义的湍流节流器。"),
            ("de", "Ein turbulenter Strömungswiderstand, definiert durch Fläche, Flossbeiwert und Öldichte."),
            ("es", "Una restricción de flujo turbulenta definida por área, coeficiente de descarga y densidad de aceite."),
            ("fr", "Un restricteur d'écoulement turbulent défini par la surface, le coefficient de décharge et la densité de l'huile."),
            ("ja", "面積、流量係数、油密度で定義される乱流制限器。"),
            ("ko", "면적, 유량 계수, 유유 밀도로 정의되는 난류 유량 제한기."),
        ]),
    );
    translation_map.set_translation_key(
        "A two-port proportional hydraulic flow control valve.",
        HashMap::from([
            (
                "en",
                "A two-port proportional hydraulic flow control valve.",
            ),
            ("zh", "二通比例液压流量控制阀。"),
            ("de", "Ein proportionales 2/2-Hydraulikstromregelventil."),
            (
                "es",
                "Una válvula proporcional hidráulica de control de flujo de dos puertos.",
            ),
            (
                "fr",
                "Une vanne proportionnelle hydraulique de débit à deux orifices.",
            ),
            ("ja", "2ポート比例油圧流量制御弁。"),
            ("ko", "2포트 비례 유압 유량 제어 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A two-port, two-position hydraulic directional valve.",
        HashMap::from([
            (
                "en",
                "A two-port, two-position hydraulic directional valve.",
            ),
            ("zh", "二位二通液压换向阀。"),
            ("de", "Ein hydraulisches 2/2-Wegeventil."),
            (
                "es",
                "Una válvula direccional hidráulica de dos puertos y dos posiciones.",
            ),
            (
                "fr",
                "Un distributeur hydraulique à deux orifices et deux positions.",
            ),
            ("ja", "2ポート2位置の油圧方向制御弁。"),
            ("ko", "2포트 2위치 유압 방향 제어 밸브."),
        ]),
    );
    translation_map.set_translation_key(
        "A variable-displacement hydraulic pump regulated by a reference pressure port.",
        HashMap::from([
            ("en", "A variable-displacement hydraulic pump regulated by a reference pressure port."),
            ("zh", "由参考压力口调节的变量液压泵。"),
            ("de", "Eine über einen Referenzdruckanschluss geregelte Verstellpumpe."),
            ("es", "Una bomba hidráulica de desplazamiento variable regulada por un puerto de presión de referencia."),
            ("fr", "Une pompe hydraulique à cylindrée variable régulée par un orifice de pression de référence."),
            ("ja", "基準圧力ポートで制御される可変変位油圧ポンプ。"),
            ("ko", "기준 압력 포트로 조절되는 가변 배량 유압 펌프."),
        ]),
    );
    translation_map.set_translation_key(
        "A variable-displacement motor converting hydraulic power to rotational mechanical power.",
        HashMap::from([
            ("en", "A variable-displacement motor converting hydraulic power to rotational mechanical power."),
            ("zh", "将液压功率转换为旋转机械功率的变量马达。"),
            ("de", "Ein Motor mit variabler Verdrängung, der Hydraulikleistung in rotatorische mechanische Leistung umwandelt."),
            ("es", "Un motor de desplazamiento variable que convierte la potencia hidráulica en potencia mecánica rotacional."),
            ("fr", "Un moteur à cylindrée variable convertissant la puissance hydraulique en puissance mécanique rotative."),
            ("ja", "油圧動力を回転動力に変換する可変変位モータ。"),
            ("ko", "유압 동력을 회전 기계 동력으로 변환하는 가변 배량 모터."),
        ]),
    );
    translation_map.set_translation_key(
        "A variable-displacement pump with a configurable displacement setting.",
        HashMap::from([
            (
                "en",
                "A variable-displacement pump with a configurable displacement setting.",
            ),
            ("zh", "具有可配置排量设置的变量泵。"),
            (
                "de",
                "Eine Pumpe mit variabler Verdrängung und einstellbarer Verdrängung.",
            ),
            (
                "es",
                "Una bomba de desplazamiento variable con ajuste de desplazamiento configurable.",
            ),
            (
                "fr",
                "Une pompe à cylindrée variable avec un réglage de cylindrée configurable.",
            ),
            ("ja", "設定可能な変位設定を持つ可変変位ポンプ。"),
            ("ko", "설정 가능한 배량 설정을 가진 가변 배량 펌프."),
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
        "Allows flow in one direction and blocks it in the other.",
        HashMap::from([
            (
                "en",
                "Allows flow in one direction and blocks it in the other.",
            ),
            ("zh", "允许一个方向的流动并阻止另一个方向。"),
            (
                "de",
                "Lässt Strömung in einer Richtung zu und blockiert sie in der anderen.",
            ),
            (
                "es",
                "Permite el flujo en una dirección y lo bloquea en la otra.",
            ),
            (
                "fr",
                "Autorise l'écoulement dans un sens et le bloque dans l'autre.",
            ),
            ("ja", "一方方向の流れを許容し、他方向は阻止します。"),
            ("ko", "한쪽 방향의 흐름은 허용하고 다른 쪽은 차단합니다."),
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
        "Area",
        HashMap::from([
            ("en", "Area"),
            ("zh", "面积"),
            ("de", "Fläche"),
            ("es", "Área"),
            ("fr", "Surface"),
            ("ja", "面積"),
            ("ko", "면적"),
        ]),
    );
    translation_map.set_translation_key(
        "At the step time, the output jumps by the amplitude, then decays exponentially back to the base value.",
        HashMap::from([
            ("en", "At the step time, the output jumps by the amplitude, then decays exponentially back to the base value."),
            ("zh", "在阶跃时刻，输出突变一个幅值，然后以指数方式回到基准值。"),
            ("de", "Zum Sprungzeitpunkt springt der Ausgang um die Amplitude und kehrt dann exponentiell zum Grundwert zurück."),
            ("es", "En el instante del escalón, la salida cambia bruscamente en la amplitud y luego vuelve exponencialmente al valor base."),
            ("fr", "À l'instant de l'échelon, la sortie varie brusquement de l'amplitude, puis revient exponentiellement à la valeur de base."),
            ("ja", "ステップ時刻に出力が振幅分だけ急変し、その後指数関数的に基準値へ戻る。"),
            ("ko", "스텝 시각에 출력이 진폭만큼 급변한 뒤 지수적으로 기준값으로 돌아간다."),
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
        "Blocks flow at a hydraulic connection point.",
        HashMap::from([
            ("en", "Blocks flow at a hydraulic connection point."),
            ("zh", "阻断液压连接点处的流量。"),
            (
                "de",
                "Blockiert den Durchfluss an einem hydraulischen Anschlusspunkt.",
            ),
            ("es", "Bloquea el flujo en un punto de conexión hidráulico."),
            ("fr", "Bloque le débit à un point de connexion hydraulique."),
            ("ja", "油圧接続点での流量を遮断します。"),
            ("ko", "유압 연결 지점의 유량을 차단합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Branch 1",
        HashMap::from([
            ("en", "Branch 1"),
            ("zh", "分支 1"),
            ("de", "Zweig 1"),
            ("es", "Rama 1"),
            ("fr", "Branche 1"),
            ("ja", "分岐 1"),
            ("ko", "분기 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Branch 1 event",
        HashMap::from([
            ("en", "Branch 1 event"),
            ("zh", "分支 1 事件"),
            ("de", "Ereignis Zweig 1"),
            ("es", "Evento de la rama 1"),
            ("fr", "Événement de la branche 1"),
            ("ja", "分岐 1 イベント"),
            ("ko", "분기 1 이벤트"),
        ]),
    );
    translation_map.set_translation_key(
        "Branch 2",
        HashMap::from([
            ("en", "Branch 2"),
            ("zh", "分支 2"),
            ("de", "Zweig 2"),
            ("es", "Rama 2"),
            ("fr", "Branche 2"),
            ("ja", "分岐 2"),
            ("ko", "분기 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Branch 2 event",
        HashMap::from([
            ("en", "Branch 2 event"),
            ("zh", "分支 2 事件"),
            ("de", "Ereignis Zweig 2"),
            ("es", "Evento de la rama 2"),
            ("fr", "Événement de la branche 2"),
            ("ja", "分岐 2 イベント"),
            ("ko", "분기 2 이벤트"),
        ]),
    );
    translation_map.set_translation_key(
        "Branch port",
        HashMap::from([
            ("en", "Branch port"),
            ("zh", "分支口"),
            ("de", "Abzweiganschluss"),
            ("es", "Puerto de derivación"),
            ("fr", "Orifice de dérivation"),
            ("ja", "分岐ポート"),
            ("ko", "분기 포트"),
        ]),
    );
    translation_map.set_translation_key(
        "Branches",
        HashMap::from([
            ("en", "Branches"),
            ("zh", "分支"),
            ("de", "Zweige"),
            ("es", "Ramas"),
            ("fr", "Branches"),
            ("ja", "分岐群"),
            ("ko", "분기들"),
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
        "Bulk modulus",
        HashMap::from([
            ("en", "Bulk modulus"),
            ("zh", "体积模量"),
            ("de", "Kompressionsmodul"),
            ("es", "Módulo de compresibilidad"),
            ("fr", "Module de compressibilité"),
            ("ja", "体積弾性率"),
            ("ko", "체적 계수"),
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
        "Center port 1",
        HashMap::from([
            ("en", "Center port 1"),
            ("zh", "中位口 1"),
            ("de", "Mittenanschluss 1"),
            ("es", "Puerto central 1"),
            ("fr", "Orifice central 1"),
            ("ja", "センタポート 1"),
            ("ko", "센터 포트 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Center port 2",
        HashMap::from([
            ("en", "Center port 2"),
            ("zh", "中位口 2"),
            ("de", "Mittenanschluss 2"),
            ("es", "Puerto central 2"),
            ("fr", "Orifice central 2"),
            ("ja", "センタポート 2"),
            ("ko", "센터 포트 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Chamber 1",
        HashMap::from([
            ("en", "Chamber 1"),
            ("zh", "油腔1"),
            ("de", "Kammer 1"),
            ("es", "Cámara 1"),
            ("fr", "Chambre 1"),
            ("ja", "油室1"),
            ("ko", "실 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Chamber 2",
        HashMap::from([
            ("en", "Chamber 2"),
            ("zh", "油腔2"),
            ("de", "Kammer 2"),
            ("es", "Cámara 2"),
            ("fr", "Chambre 2"),
            ("ja", "油室2"),
            ("ko", "실 2"),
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
        "Closing pilot",
        HashMap::from([
            ("en", "Closing pilot"),
            ("zh", "关闭先导口"),
            ("de", "Schließender Steueranschluss"),
            ("es", "Piloto de cierre"),
            ("fr", "Pilote de fermeture"),
            ("ja", "閉側パイロット"),
            ("ko", "폐쇄 파일럿"),
        ]),
    );
    translation_map.set_translation_key(
        "Comparison operator",
        HashMap::from([
            ("en", "Comparison operator"),
            ("zh", "比较运算符"),
            ("de", "Vergleichsoperator"),
            ("es", "Operador de comparación"),
            ("fr", "Opérateur de comparaison"),
            ("ja", "比較演算子"),
            ("ko", "비교 연산자"),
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
        "Connects the higher-pressure hydraulic inlet to the outlet port.",
        HashMap::from([
            (
                "en",
                "Connects the higher-pressure hydraulic inlet to the outlet port.",
            ),
            ("zh", "将较高压力的液压入口连接到出口。"),
            (
                "de",
                "Verbindet den Hydraulikeingang mit dem höheren Druck mit dem Ausgang.",
            ),
            (
                "es",
                "Conecta la entrada hidráulica de mayor presión con el puerto de salida.",
            ),
            (
                "fr",
                "Connecte l'entrée hydraulique à plus haute pression à l'orifice de sortie.",
            ),
            ("ja", "より高圧な油圧入口を出口ポートに接続します。"),
            ("ko", "더 높은 압력의 유압 입구를 출구 포트에 연결합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Connects three hydraulic ports without adding dynamics.",
        HashMap::from([
            (
                "en",
                "Connects three hydraulic ports without adding dynamics.",
            ),
            ("zh", "在不增加动力学的情况下连接三个液压端口。"),
            (
                "de",
                "Verbindet drei Hydraulikanschlüsse ohne zusätzliche Dynamik.",
            ),
            (
                "es",
                "Conecta tres puertos hidráulicos sin añadir dinámica.",
            ),
            (
                "fr",
                "Connecte trois orifices hydrauliques sans ajouter de dynamique.",
            ),
            ("ja", "動特性を追加せずに3つの油圧ポートを接続します。"),
            (
                "ko",
                "동역학을 추가하지 않고 세 개의 유압 포트를 연결합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Connects two Petri-net ports directly.",
        HashMap::from([
            ("en", "Connects two Petri-net ports directly."),
            ("zh", "直接连接两个Petri网端口。"),
            ("de", "Verbindet zwei Petrinetz-Anschlüsse direkt."),
            ("es", "Conecta dos puertos de red de Petri directamente."),
            ("fr", "Connecte directement deux ports de réseau de Petri."),
            ("ja", "2つのペトリネットポートを直接接続します。"),
            ("ko", "두 페트리 넷 포트를 직접 연결합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Connects two hydraulic ports without adding dynamics.",
        HashMap::from([
            (
                "en",
                "Connects two hydraulic ports without adding dynamics.",
            ),
            ("zh", "连接两个液压端口而不增加动力学。"),
            (
                "de",
                "Verbindet zwei Hydraulikanschlüsse ohne zusätzliche Dynamik.",
            ),
            ("es", "Conecta dos puertos hidráulicos sin añadir dinámica."),
            (
                "fr",
                "Connecte deux ports hydrauliques sans ajouter de dynamique.",
            ),
            ("ja", "動力学を追加せず2つの油圧ポートを接続します。"),
            ("ko", "동역학을 추가하지 않고 두 유압 포트를 연결합니다."),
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
        "Control port",
        HashMap::from([
            ("en", "Control port"),
            ("zh", "控制口"),
            ("de", "Steueranschluss"),
            ("es", "Puerto de control"),
            ("fr", "Orifice de commande"),
            ("ja", "制御ポート"),
            ("ko", "제어 포트"),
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
        "Controls overrunning hydraulic loads using pilot pressure and a configured area ratio.",
        HashMap::from([
            ("en", "Controls overrunning hydraulic loads using pilot pressure and a configured area ratio."),
            ("zh", "利用先导压力和配置的面积比控制超速液压负载。"),
            ("de", "Steuert ziehende Hydrauliklasten mittels Steuerdruck und konfiguriertem Flächenverhältnis."),
            ("es", "Controla cargas hidráulicas motrices mediante presión piloto y una relación de áreas configurada."),
            ("fr", "Contrôle les charges hydrauliques entraînantes à l'aide de la pression pilote et d'un rapport de surfaces configuré."),
            ("ja", "パイロット圧力と設定された面積比を用いて過走油圧負荷を制御します。"),
            ("ko", "파일럿 압력과 설정된 면적비를 사용하여 과주행 유압 부하를 제어합니다."),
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
        "Cracking pressure",
        HashMap::from([
            ("en", "Cracking pressure"),
            ("zh", "开启压力"),
            ("de", "Öffnungsdruck"),
            ("es", "Presión de apertura"),
            ("fr", "Pression d'ouverture"),
            ("ja", "クラッキング圧力"),
            ("ko", "크래킹 압력"),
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
        "Dead volume 1",
        HashMap::from([
            ("en", "Dead volume 1"),
            ("zh", "死容积1"),
            ("de", "Totvolumen 1"),
            ("es", "Volumen muerto 1"),
            ("fr", "Volume mort 1"),
            ("ja", "デッドボリューム 1"),
            ("ko", "데드 볼륨 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Dead volume 2",
        HashMap::from([
            ("en", "Dead volume 2"),
            ("zh", "死容积2"),
            ("de", "Totvolumen 2"),
            ("es", "Volumen muerto 2"),
            ("fr", "Volume mort 2"),
            ("ja", "デッドボリューム 2"),
            ("ko", "데드 볼륨 2"),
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
        "Differential pressure",
        HashMap::from([
            ("en", "Differential pressure"),
            ("zh", "压差"),
            ("de", "Differenzdruck"),
            ("es", "Presión diferencial"),
            ("fr", "Pression différentielle"),
            ("ja", "差圧"),
            ("ko", "차압"),
        ]),
    );
    translation_map.set_translation_key(
        "Discharge coefficient",
        HashMap::from([
            ("en", "Discharge coefficient"),
            ("zh", "流量系数"),
            ("de", "Flussbeiwert"),
            ("es", "Coeficiente de descarga"),
            ("fr", "Coefficient de décharge"),
            ("ja", "流量係数"),
            ("ko", "유량 계수"),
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
        "Displacement",
        HashMap::from([
            ("en", "Displacement"),
            ("zh", "排量"),
            ("de", "Verdrängung"),
            ("es", "Desplazamiento"),
            ("fr", "Déplacement"),
            ("ja", "変位量"),
            ("ko", "배량"),
        ]),
    );
    translation_map.set_translation_key(
        "Displacement command",
        HashMap::from([
            ("en", "Displacement command"),
            ("zh", "排量指令"),
            ("de", "Verdrängungsvorgabe"),
            ("es", "Consigna de cilindrada"),
            ("fr", "Consigne de cylindrée"),
            ("ja", "押しのけ容積指令"),
            ("ko", "배기량 명령"),
        ]),
    );
    translation_map.set_translation_key(
        "Displacement setting",
        HashMap::from([
            ("en", "Displacement setting"),
            ("zh", "排量设置"),
            ("de", "Verdrängungseinstellung"),
            ("es", "Ajuste de desplazamiento"),
            ("fr", "Réglage du déplacement"),
            ("ja", "変位設定"),
            ("ko", "배량 설정"),
        ]),
    );
    translation_map.set_translation_key(
        "Displacement setting when unconnected",
        HashMap::from([
            ("en", "Displacement setting when unconnected"),
            ("zh", "未连接时的排量设定"),
            ("de", "Verdrängungseinstellung ohne Verbindung"),
            ("es", "Ajuste de cilindrada sin conexión"),
            ("fr", "Réglage de cylindrée sans connexion"),
            ("ja", "未接続時の押しのけ容積設定"),
            ("ko", "미연결 시 배기량 설정"),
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
        "Dynamic viscosity",
        HashMap::from([
            ("en", "Dynamic viscosity"),
            ("zh", "动力粘度"),
            ("de", "Dynamische Viskosität"),
            ("es", "Viscosidad dinámica"),
            ("fr", "Viscosité dynamique"),
            ("ja", "動粘度"),
            ("ko", "동점도"),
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
        "Edge triggered",
        HashMap::from([
            ("en", "Edge triggered"),
            ("zh", "边沿触发"),
            ("de", "Flankengesteuert"),
            ("es", "Disparado por flanco"),
            ("fr", "Déclenché sur front"),
            ("ja", "エッジトリガ"),
            ("ko", "에지 트리거"),
        ]),
    );
    translation_map.set_translation_key(
        "Energy flow",
        HashMap::from([
            ("en", "Energy flow"),
            ("zh", "能量流"),
            ("de", "Energiefluss"),
            ("es", "Flujo de energía"),
            ("fr", "Flux d'énergie"),
            ("ja", "エネルギー流"),
            ("ko", "에너지 흐름"),
        ]),
    );
    translation_map.set_translation_key(
        "Equivalent wall viscosity",
        HashMap::from([
            ("en", "Equivalent wall viscosity"),
            ("zh", "等效壁面粘度"),
            ("de", "Äquivalente Wandviskosität"),
            ("es", "Viscosidad de pared equivalente"),
            ("fr", "Viscosité de paroi équivalente"),
            ("ja", "等価壁面粘度"),
            ("ko", "등가 벽 점도"),
        ]),
    );
    translation_map.set_translation_key(
        "Estimation method",
        HashMap::from([
            ("en", "Estimation method"),
            ("zh", "估算方法"),
            ("de", "Schätzverfahren"),
            ("es", "Método de estimación"),
            ("fr", "Méthode d'estimation"),
            ("ja", "推定手法"),
            ("ko", "추정 방법"),
        ]),
    );
    translation_map.set_translation_key(
        "Event",
        HashMap::from([
            ("en", "Event"),
            ("zh", "事件"),
            ("de", "Ereignis"),
            ("es", "Evento"),
            ("fr", "Événement"),
            ("ja", "イベント"),
            ("ko", "이벤트"),
        ]),
    );
    translation_map.set_translation_key(
        "Event 1",
        HashMap::from([
            ("en", "Event 1"),
            ("zh", "事件 1"),
            ("de", "Ereignis 1"),
            ("es", "Evento 1"),
            ("fr", "Événement 1"),
            ("ja", "イベント 1"),
            ("ko", "이벤트 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Event 2",
        HashMap::from([
            ("en", "Event 2"),
            ("zh", "事件 2"),
            ("de", "Ereignis 2"),
            ("es", "Evento 2"),
            ("fr", "Événement 2"),
            ("ja", "イベント 2"),
            ("ko", "이벤트 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Exponentially weighted moving average (R-test)",
        HashMap::from([
            ("en", "Exponentially weighted moving average (R-test)"),
            ("zh", "指数加权移动平均（R检验）"),
            (
                "de",
                "Exponentiell gewichteter gleitender Mittelwert (R-Test)",
            ),
            ("es", "Media móvil ponderada exponencialmente (prueba R)"),
            ("fr", "Moyenne mobile exponentiellement pondérée (test R)"),
            ("ja", "指数加重移動平均（R検定）"),
            ("ko", "지수 가중 이동 평균(R 검정)"),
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
        "File type",
        HashMap::from([
            ("en", "File type"),
            ("zh", "文件类型"),
            ("de", "Dateityp"),
            ("es", "Tipo de archivo"),
            ("fr", "Type de fichier"),
            ("ja", "ファイル形式"),
            ("ko", "파일 형식"),
        ]),
    );
    translation_map.set_translation_key(
        "Filter factor 1",
        HashMap::from([
            ("en", "Filter factor 1"),
            ("zh", "滤波因子1"),
            ("de", "Filterfaktor 1"),
            ("es", "Factor de filtro 1"),
            ("fr", "Facteur de filtre 1"),
            ("ja", "フィルタ係数1"),
            ("ko", "필터 계수 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Filter factor 2",
        HashMap::from([
            ("en", "Filter factor 2"),
            ("zh", "滤波因子2"),
            ("de", "Filterfaktor 2"),
            ("es", "Factor de filtro 2"),
            ("fr", "Facteur de filtre 2"),
            ("ja", "フィルタ係数2"),
            ("ko", "필터 계수 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Filter factor 3",
        HashMap::from([
            ("en", "Filter factor 3"),
            ("zh", "滤波因子3"),
            ("de", "Filterfaktor 3"),
            ("es", "Factor de filtro 3"),
            ("fr", "Facteur de filtre 3"),
            ("ja", "フィルタ係数3"),
            ("ko", "필터 계수 3"),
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
        "Flow",
        HashMap::from([
            ("en", "Flow"),
            ("zh", "流量"),
            ("de", "Fluss"),
            ("es", "Caudal"),
            ("fr", "Débit"),
            ("ja", "流量"),
            ("ko", "유량"),
        ]),
    );
    translation_map.set_translation_key(
        "Flow coefficient",
        HashMap::from([
            ("en", "Flow coefficient"),
            ("zh", "流量系数"),
            ("de", "Flussbeiwert"),
            ("es", "Coeficiente de flujo"),
            ("fr", "Coefficient de débit"),
            ("ja", "流量係数"),
            ("ko", "유량 계수"),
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
        "Gas constant",
        HashMap::from([
            ("en", "Gas constant"),
            ("zh", "气体常数"),
            ("de", "Gaskonstante"),
            ("es", "Constante de gas"),
            ("fr", "Constante des gaz"),
            ("ja", "気体定数"),
            ("ko", "기체 상수"),
        ]),
    );
    translation_map.set_translation_key(
        "Gas mass",
        HashMap::from([
            ("en", "Gas mass"),
            ("zh", "气体质量"),
            ("de", "Gasmasse"),
            ("es", "Masa de gas"),
            ("fr", "Masse de gaz"),
            ("ja", "気体質量"),
            ("ko", "기체 질량"),
        ]),
    );
    translation_map.set_translation_key(
        "Gas pressure",
        HashMap::from([
            ("en", "Gas pressure"),
            ("zh", "气体压力"),
            ("de", "Gasdruck"),
            ("es", "Presión del gas"),
            ("fr", "Pression du gaz"),
            ("ja", "ガス圧力"),
            ("ko", "가스 압력"),
        ]),
    );
    translation_map.set_translation_key(
        "Gas volume",
        HashMap::from([
            ("en", "Gas volume"),
            ("zh", "气体体积"),
            ("de", "Gasvolumen"),
            ("es", "Volumen del gas"),
            ("fr", "Volume de gaz"),
            ("ja", "ガス体積"),
            ("ko", "가스 체적"),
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
        "Heat conductance",
        HashMap::from([
            ("en", "Heat conductance"),
            ("zh", "热导"),
            ("de", "Wärmeleitwert"),
            ("es", "Conductancia térmica"),
            ("fr", "Conductance thermique"),
            ("ja", "熱伝導"),
            ("ko", "열전도"),
        ]),
    );
    translation_map.set_translation_key(
        "Hysteresis pressure",
        HashMap::from([
            ("en", "Hysteresis pressure"),
            ("zh", "迟滞压力"),
            ("de", "Hysteresedruck"),
            ("es", "Presión de histéresis"),
            ("fr", "Pression d'hystérésis"),
            ("ja", "ヒステリシス圧力"),
            ("ko", "히스테리시스 압력"),
        ]),
    );
    translation_map.set_translation_key(
        "Impeller diameter",
        HashMap::from([
            ("en", "Impeller diameter"),
            ("zh", "叶轮直径"),
            ("de", "Laufraddurchmesser"),
            ("es", "Diámetro del impulsor"),
            ("fr", "Diamètre de la roue"),
            ("ja", "インペラ径"),
            ("ko", "임펠러 직경"),
        ]),
    );
    translation_map.set_translation_key(
        "Impeller width",
        HashMap::from([
            ("en", "Impeller width"),
            ("zh", "叶轮宽度"),
            ("de", "Laufradbreite"),
            ("es", "Ancho del impulsor"),
            ("fr", "Largeur de la roue"),
            ("ja", "インペラ幅"),
            ("ko", "임펠러 폭"),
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
        "Imposes a configured flow on a hydraulic connection point.",
        HashMap::from([
            (
                "en",
                "Imposes a configured flow on a hydraulic connection point.",
            ),
            ("zh", "对液压连接点施加配置的流量。"),
            (
                "de",
                "Erzwingt einen konfigurierten Fluss an einem Hydraulik-Anschlusspunkt.",
            ),
            (
                "es",
                "Impone un caudal configurado a un punto de conexión hidráulico.",
            ),
            (
                "fr",
                "Impose un débit configuré à un point de connexion hydraulique.",
            ),
            ("ja", "設定された流量を油圧接続点に強制します。"),
            ("ko", "설정된 유량을 유압 연결점에 강제합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Imposes a configured mass flow and temperature on a pneumatic connection point.",
        HashMap::from([
            ("en", "Imposes a configured mass flow and temperature on a pneumatic connection point."),
            ("zh", "对气动连接点施加配置的质量流量和温度。"),
            ("de", "Erzwingt einen konfigurierten Massenstrom und eine konfigurierte Temperatur an einem pneumatischen Anschlusspunkt."),
            ("es", "Impone un flujo másico y una temperatura configurados a un punto de conexión neumático."),
            ("fr", "Impose un débit massique et une température configurés à un point de connexion pneumatique."),
            ("ja", "設定された質量流量と温度を空気圧接続点に強制します。"),
            ("ko", "설정된 질량 유량과 온도를 공기압 연결점에 강제합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Imposes a configured pressure and temperature on a pneumatic connection point.",
        HashMap::from([
            ("en", "Imposes a configured pressure and temperature on a pneumatic connection point."),
            ("zh", "对气动连接点施加配置的压力和温度。"),
            ("de", "Erzwingt einen konfigurierten Druck und eine konfigurierte Temperatur an einem pneumatischen Anschlusspunkt."),
            ("es", "Impone una presión y una temperatura configuradas a un punto de conexión neumático."),
            ("fr", "Impose une pression et une température configurées à un point de connexion pneumatique."),
            ("ja", "設定された圧力と温度を空気圧接続点に強制します。"),
            ("ko", "설정된 압력과 온도를 공기압 연결점에 강제합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Imposes a configured pressure on a hydraulic connection point.",
        HashMap::from([
            (
                "en",
                "Imposes a configured pressure on a hydraulic connection point.",
            ),
            ("zh", "对液压连接点施加配置的压力。"),
            (
                "de",
                "Erzwingt einen konfigurierten Druck an einem Hydraulik-Anschlusspunkt.",
            ),
            (
                "es",
                "Impone una presión configurada a un punto de conexión hidráulico.",
            ),
            (
                "fr",
                "Impose une pression configurée à un point de connexion hydraulique.",
            ),
            ("ja", "設定された圧力を油圧接続点に強制します。"),
            ("ko", "설정된 압력을 유압 연결점에 강제합니다."),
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
        "Initiates a Petri-net token when the event input triggers.",
        HashMap::from([
            (
                "en",
                "Initiates a Petri-net token when the event input triggers.",
            ),
            ("zh", "当事件输入触发时启动Petri网令牌。"),
            (
                "de",
                "Erzeugt ein Petrinetz-Token, wenn der Ereigniseingang auslöst.",
            ),
            (
                "es",
                "Inicia un token de red de Petri cuando se dispara la entrada de evento.",
            ),
            (
                "fr",
                "Initie un jeton de réseau de Petri lorsque l'entrée d'événement se déclenche.",
            ),
            (
                "ja",
                "イベント入力がトリガされるとペトリネットトークンを生成します。",
            ),
            (
                "ko",
                "이벤트 입력이 트리거될 때 페트리 넷 토큰을 생성합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "Inlet 1",
        HashMap::from([
            ("en", "Inlet 1"),
            ("zh", "入口 1"),
            ("de", "Eingang 1"),
            ("es", "Entrada 1"),
            ("fr", "Entrée 1"),
            ("ja", "入口 1"),
            ("ko", "입구 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Inlet 2",
        HashMap::from([
            ("en", "Inlet 2"),
            ("zh", "入口 2"),
            ("de", "Eingang 2"),
            ("es", "Entrada 2"),
            ("fr", "Entrée 2"),
            ("ja", "入口 2"),
            ("ko", "입구 2"),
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
        "Interpolates a scalar output from a three-dimensional lookup table.",
        HashMap::from([
            ("en", "Interpolates a scalar output from a three-dimensional lookup table."),
            ("zh", "从三维查找表插值标量输出。"),
            ("de", "Interpoliert einen Skalarausgang aus einer dreidimensionalen Nachschlagetabelle."),
            ("es", "Interpola una salida escalar a partir de una tabla de búsqueda tridimensional."),
            ("fr", "Interpole une sortie scalaire à partir d'une table de correspondance tridimensionnelle."),
            ("ja", "3次元ルックアップテーブルからスカラー出力を補間する。"),
            ("ko", "3차원 룩업 테이블에서 스칼라 출력을 보간한다."),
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
        "Leakage coefficient",
        HashMap::from([
            ("en", "Leakage coefficient"),
            ("zh", "泄漏系数"),
            ("de", "Leckage-Koeffizient"),
            ("es", "Coeficiente de fugas"),
            ("fr", "Coefficient de fuite"),
            ("ja", "漏れ係数"),
            ("ko", "누설 계수"),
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
        "Limits upstream hydraulic pressure by relieving flow above the configured threshold.",
        HashMap::from([
            ("en", "Limits upstream hydraulic pressure by relieving flow above the configured threshold."),
            ("zh", "通过在超过配置阈值时溢流来限制上游液压压力。"),
            ("de", "Begrenzt den vorgelagerten Hydraulikdruck durch Abblasen über dem konfigurierten Schwellenwert."),
            ("es", "Limita la presión hidráulica aguas arriba aliviando el flujo por encima del umbral configurado."),
            ("fr", "Limite la pression hydraulique en amont en déchargeant le débit au-dessus du seuil configuré."),
            ("ja", "設定されたしきい値を超えると流量を逃がして上流の油圧を制限します。"),
            ("ko", "설정된 임계값을 초과할 때 유량을 배출하여 상류 유압을 제한합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Line diameter",
        HashMap::from([
            ("en", "Line diameter"),
            ("zh", "管路直径"),
            ("de", "Leitungsdurchmesser"),
            ("es", "Diámetro de línea"),
            ("fr", "Diamètre de la tuyauterie"),
            ("ja", "配管直径"),
            ("ko", "배관 직경"),
        ]),
    );
    translation_map.set_translation_key(
        "Line length",
        HashMap::from([
            ("en", "Line length"),
            ("zh", "管路长度"),
            ("de", "Leitungslänge"),
            ("es", "Longitud de línea"),
            ("fr", "Longitud de la tuyauterie"),
            ("ja", "配管長"),
            ("ko", "배관 길이"),
        ]),
    );
    translation_map.set_translation_key(
        "Linearisation coefficient",
        HashMap::from([
            ("en", "Linearisation coefficient"),
            ("zh", "线性化系数"),
            ("de", "Linearisierungskoeffizient"),
            ("es", "Coeficiente de linealización"),
            ("fr", "Coefficient de linéarisation"),
            ("ja", "線形化係数"),
            ("ko", "선형화 계수"),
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
        "Load-sensing port",
        HashMap::from([
            ("en", "Load-sensing port"),
            ("zh", "负载敏感口"),
            ("de", "Load-Sensing-Anschluss"),
            ("es", "Puerto de detección de carga"),
            ("fr", "Orifice de détection de charge"),
            ("ja", "ロードセンシングポート"),
            ("ko", "부하 감지 포트"),
        ]),
    );
    translation_map.set_translation_key(
        "Logged variables",
        HashMap::from([
            ("en", "Logged variables"),
            ("zh", "记录的变量"),
            ("de", "Protokollierte Variablen"),
            ("es", "Variables registradas"),
            ("fr", "Variables enregistrées"),
            ("ja", "記録する変数"),
            ("ko", "기록 변수"),
        ]),
    );
    translation_map.set_translation_key(
        "Logging interval",
        HashMap::from([
            ("en", "Logging interval"),
            ("zh", "记录间隔"),
            ("de", "Aufzeichnungsintervall"),
            ("es", "Intervalo de registro"),
            ("fr", "Intervalle d'enregistrement"),
            ("ja", "記録間隔"),
            ("ko", "기록 간격"),
        ]),
    );
    translation_map.set_translation_key(
        "Logs connected input signals to a file at the configured interval.",
        HashMap::from([
            ("en", "Logs connected input signals to a file at the configured interval."),
            ("zh", "以配置的间隔将连接的输入信号记录到文件。"),
            ("de", "Zeichnet angeschlossene Eingangssignale im konfigurierten Intervall in eine Datei auf."),
            ("es", "Registra las señales de entrada conectadas en un archivo con el intervalo configurado."),
            ("fr", "Enregistre les signaux d'entrée connectés dans un fichier à l'intervalle configuré."),
            ("ja", "接続された入力信号を設定された間隔でファイルに記録する。"),
            ("ko", "연결된 입력 신호를 설정된 간격으로 파일에 기록한다."),
        ]),
    );
    translation_map.set_translation_key(
        "Logical threshold",
        HashMap::from([
            ("en", "Logical threshold"),
            ("zh", "逻辑阈值"),
            ("de", "Logikschwelle"),
            ("es", "Umbral lógico"),
            ("fr", "Seuil logique"),
            ("ja", "論理しきい値"),
            ("ko", "논리 임계값"),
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
        "Maintains a constant pressure differential across a hydraulic orifice.",
        HashMap::from([
            ("en", "Maintains a constant pressure differential across a hydraulic orifice."),
            ("zh", "在液压节流口两端保持恒定压差。"),
            ("de", "Hält eine konstante Druckdifferenz über einer Hydraulikblende aufrecht."),
            ("es", "Mantiene una diferencia de presión constante a través de un orificio hidráulico."),
            ("fr", "Maintient une différence de pression constante aux bornes d'un orifice hydraulique."),
            ("ja", "油圧オリフィス間の圧力差を一定に保ちます。"),
            ("ko", "유압 오리피스 양단의 압력 차이를 일정하게 유지합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Mass flow",
        HashMap::from([
            ("en", "Mass flow"),
            ("zh", "质量流量"),
            ("de", "Massenstrom"),
            ("es", "Flujo másico"),
            ("fr", "Débit massique"),
            ("ja", "質量流量"),
            ("ko", "질량 유량"),
        ]),
    );
    translation_map.set_translation_key(
        "Mass flow rate",
        HashMap::from([
            ("en", "Mass flow rate"),
            ("zh", "质量流量"),
            ("de", "Massenstrom"),
            ("es", "Flujo másico"),
            ("fr", "Débit massique"),
            ("ja", "質量流量"),
            ("ko", "질량 유량"),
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
        "Maximum flow",
        HashMap::from([
            ("en", "Maximum flow"),
            ("zh", "最大流量"),
            ("de", "Maximaler Durchfluss"),
            ("es", "Caudal máximo"),
            ("fr", "Débit maximal"),
            ("ja", "最大流量"),
            ("ko", "최대 유량"),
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
        "Maximum opening",
        HashMap::from([
            ("en", "Maximum opening"),
            ("zh", "最大开度"),
            ("de", "Maximale Öffnung"),
            ("es", "Apertura máxima"),
            ("fr", "Ouverture maximale"),
            ("ja", "最大開度"),
            ("ko", "최대 개도"),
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
        "Measures the energy flow at a pneumatic connection point.",
        HashMap::from([
            (
                "en",
                "Measures the energy flow at a pneumatic connection point.",
            ),
            ("zh", "测量气动连接点处的能量流。"),
            (
                "de",
                "Miss den Energiefluss an einem pneumatischen Anschlusspunkt.",
            ),
            (
                "es",
                "Mide el flujo de energía en un punto de conexión neumático.",
            ),
            (
                "fr",
                "Mesure le flux d'énergie en un point de connexion pneumatique.",
            ),
            ("ja", "空気圧接続点のエネルギー流を測定します。"),
            ("ko", "공기압 연결점의 에너지 흐름을 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the flow through a hydraulic connection point.",
        HashMap::from([
            (
                "en",
                "Measures the flow through a hydraulic connection point.",
            ),
            ("zh", "测量流过液压连接点的流量。"),
            ("de", "Miss den Fluss durch einen Hydraulik-Anschlusspunkt."),
            (
                "es",
                "Mide el caudal a través de un punto de conexión hidráulico.",
            ),
            (
                "fr",
                "Mesure le débit à travers un point de connexion hydraulique.",
            ),
            ("ja", "油圧接続点を流れる流量を測定します。"),
            ("ko", "유압 연결점을 통과하는 유량을 측정합니다."),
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
        "Measures the hydraulic power transmitted through a connection point.",
        HashMap::from([
            (
                "en",
                "Measures the hydraulic power transmitted through a connection point.",
            ),
            ("zh", "测量通过连接点传输的液压功率。"),
            (
                "de",
                "Misst die über einen Anschlusspunkt übertragene Hydraulikleistung.",
            ),
            (
                "es",
                "Mide la potencia hidráulica transmitida a través de un punto de conexión.",
            ),
            (
                "fr",
                "Mesure la puissance hydraulique transmise par un point de connexion.",
            ),
            ("ja", "接続点を通過する油圧動力を測定します。"),
            ("ko", "연결 지점을 통해 전달되는 유압 동력을 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the mass flow through a pneumatic connection point.",
        HashMap::from([
            (
                "en",
                "Measures the mass flow through a pneumatic connection point.",
            ),
            ("zh", "测量流过气动连接点的质量流量。"),
            (
                "de",
                "Miss den Massenstrom durch einen pneumatischen Anschlusspunkt.",
            ),
            (
                "es",
                "Mide el flujo másico a través de un punto de conexión neumático.",
            ),
            (
                "fr",
                "Mesure le débit massique à travers un point de connexion pneumatique.",
            ),
            ("ja", "空気圧接続点を流れる質量流量を測定します。"),
            ("ko", "공기압 연결점을 통과하는 질량 유량을 측정합니다."),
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
        "Measures the pressure at a hydraulic connection point.",
        HashMap::from([
            (
                "en",
                "Measures the pressure at a hydraulic connection point.",
            ),
            ("zh", "测量液压连接点处的压力。"),
            ("de", "Miss den Druck an einem Hydraulik-Anschlusspunkt."),
            ("es", "Mide la presión en un punto de conexión hidráulico."),
            (
                "fr",
                "Mesure la pression en un point de connexion hydraulique.",
            ),
            ("ja", "油圧接続点の圧力を測定します。"),
            ("ko", "유압 연결점의 압력을 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the pressure at a pneumatic connection point.",
        HashMap::from([
            (
                "en",
                "Measures the pressure at a pneumatic connection point.",
            ),
            ("zh", "测量气动连接点处的压力。"),
            (
                "de",
                "Miss den Druck an einem pneumatischen Anschlusspunkt.",
            ),
            ("es", "Mide la presión en un punto de conexión neumático."),
            (
                "fr",
                "Mesure la pression en un point de connexion pneumatique.",
            ),
            ("ja", "空気圧接続点の圧力を測定します。"),
            ("ko", "공기압 연결점의 압력을 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the pressure difference between two hydraulic connection points.",
        HashMap::from([
            (
                "en",
                "Measures the pressure difference between two hydraulic connection points.",
            ),
            ("zh", "测量两个液压连接点之间的压差。"),
            (
                "de",
                "Miss die Druckdifferenz zwischen zwei Hydraulik-Anschlusspunkten.",
            ),
            (
                "es",
                "Mide la diferencia de presión entre dos puntos de conexión hidráulicos.",
            ),
            (
                "fr",
                "Mesure la différence de pression entre deux points de connexion hydrauliques.",
            ),
            ("ja", "2つの油圧接続点間の圧差を測定します。"),
            ("ko", "두 유압 연결점 사이의 차압을 측정합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Measures the temperature at a pneumatic connection point.",
        HashMap::from([
            (
                "en",
                "Measures the temperature at a pneumatic connection point.",
            ),
            ("zh", "测量气动连接点处的温度。"),
            (
                "de",
                "Miss die Temperatur an einem pneumatischen Anschlusspunkt.",
            ),
            (
                "es",
                "Mide la temperatura en un punto de conexión neumático.",
            ),
            (
                "fr",
                "Mesure la température en un point de connexion pneumatique.",
            ),
            ("ja", "空気圧接続点の温度を測定します。"),
            ("ko", "공기압 연결점의 온도를 측정합니다."),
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
        "Merges multiple alternative Petri-net branches into a single output flow.",
        HashMap::from([
            ("en", "Merges multiple alternative Petri-net branches into a single output flow."),
            ("zh", "将多个备选Petri网分支合并为单个输出流。"),
            ("de", "Führt mehrere alternative Petrinetz-Zweige zu einem einzelnen Ausgangsfluss zusammen."),
            ("es", "Combina múltiples ramas alternativas de red de Petri en un único flujo de salida."),
            ("fr", "Fusionne plusieurs branches alternatives de réseau de Petri en un seul flux de sortie."),
            ("ja", "複数の代替ペトリネット分岐を単一の出力フローに合流します。"),
            ("ko", "여러 대안 페트리 넷 분기를 단일 출력 흐름으로 병합합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Merges two alternative Petri-net branches into a single output flow.",
        HashMap::from([
            ("en", "Merges two alternative Petri-net branches into a single output flow."),
            ("zh", "将两个备选Petri网分支合并为单个输出流。"),
            ("de", "Führt zwei alternative Petrinetz-Zweige zu einem einzelnen Ausgangsfluss zusammen."),
            ("es", "Combina dos ramas alternativas de red de Petri en un único flujo de salida."),
            ("fr", "Fusionne deux branches alternatives de réseau de Petri en un seul flux de sortie."),
            ("ja", "2つの代替ペトリネット分岐を単一の出力フローに合流します。"),
            ("ko", "두 개의 대안 페트리 넷 분기를 단일 출력 흐름으로 병합합니다."),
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
        "Minimum pressure",
        HashMap::from([
            ("en", "Minimum pressure"),
            ("zh", "最小压力"),
            ("de", "Mindestdruck"),
            ("es", "Presión mínima"),
            ("fr", "Pression minimale"),
            ("ja", "最小圧力"),
            ("ko", "최소 압력"),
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
        "Natural frequency",
        HashMap::from([
            ("en", "Natural frequency"),
            ("zh", "固有频率"),
            ("de", "Eigenfrequenz"),
            ("es", "Frecuencia natural"),
            ("fr", "Fréquence propre"),
            ("ja", "固有振動数"),
            ("ko", "고유 진동수"),
        ]),
    );
    translation_map.set_translation_key(
        "Noise standard deviation",
        HashMap::from([
            ("en", "Noise standard deviation"),
            ("zh", "噪声标准差"),
            ("de", "Rauschstandardabweichung"),
            ("es", "Desviación estándar del ruido"),
            ("fr", "Écart-type du bruit"),
            ("ja", "ノイズ標準偏差"),
            ("ko", "노이즈 표준 편차"),
        ]),
    );
    translation_map.set_translation_key(
        "Nominal flow",
        HashMap::from([
            ("en", "Nominal flow"),
            ("zh", "额定流量"),
            ("de", "Nenndurchfluss"),
            ("es", "Caudal nominal"),
            ("fr", "Débit nominal"),
            ("ja", "定格流量"),
            ("ko", "정격 유량"),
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
        "Oil density",
        HashMap::from([
            ("en", "Oil density"),
            ("zh", "油液密度"),
            ("de", "Öldichte"),
            ("es", "Densidad de aceite"),
            ("fr", "Densité de l'huile"),
            ("ja", "油密度"),
            ("ko", "유유 밀도"),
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
        "Opening pilot",
        HashMap::from([
            ("en", "Opening pilot"),
            ("zh", "开启先导口"),
            ("de", "Öffnender Steueranschluss"),
            ("es", "Piloto de apertura"),
            ("fr", "Pilote d'ouverture"),
            ("ja", "開側パイロット"),
            ("ko", "개방 파일럿"),
        ]),
    );
    translation_map.set_translation_key(
        "Outlet",
        HashMap::from([
            ("en", "Outlet"),
            ("zh", "出口"),
            ("de", "Ausgang"),
            ("es", "Salida"),
            ("fr", "Sortie"),
            ("ja", "出口"),
            ("ko", "출구"),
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
        "Output log file",
        HashMap::from([
            ("en", "Output log file"),
            ("zh", "输出日志文件"),
            ("de", "Ausgabedatei für das Protokoll"),
            ("es", "Archivo de registro de salida"),
            ("fr", "Fichier journal de sortie"),
            ("ja", "出力ログファイル"),
            ("ko", "출력 로그 파일"),
        ]),
    );
    translation_map.set_translation_key(
        "Outputs 1 when the input signal has reached steady state, otherwise 0.",
        HashMap::from([
            ("en", "Outputs 1 when the input signal has reached steady state, otherwise 0."),
            ("zh", "当输入信号达到稳态时输出1，否则输出0。"),
            ("de", "Gibt 1 aus, wenn das Eingangssignal den Stationärzustand erreicht hat, sonst 0."),
            ("es", "Emite 1 cuando la señal de entrada ha alcanzado el estado estacionario; en caso contrario, 0."),
            ("fr", "Sort 1 lorsque le signal d'entrée a atteint l'état permanent, sinon 0."),
            ("ja", "入力信号が定常状態に達した場合1、それ以外は0を出力する。"),
            ("ko", "입력 신호가 정상 상태에 도달하면 1을, 그렇지 않으면 0을 출력한다."),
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
        "Outside temperature",
        HashMap::from([
            ("en", "Outside temperature"),
            ("zh", "环境温度"),
            ("de", "Außentemperatur"),
            ("es", "Temperatura exterior"),
            ("fr", "Température extérieure"),
            ("ja", "外部温度"),
            ("ko", "외부 온도"),
        ]),
    );
    translation_map.set_translation_key(
        "Pilot area ratio",
        HashMap::from([
            ("en", "Pilot area ratio"),
            ("zh", "先导面积比"),
            ("de", "Steuerflächenverhältnis"),
            ("es", "Relación de área piloto"),
            ("fr", "Rapport de surface pilote"),
            ("ja", "パイロット面積比"),
            ("ko", "파일럿 면적비"),
        ]),
    );
    translation_map.set_translation_key(
        "Pilot port",
        HashMap::from([
            ("en", "Pilot port"),
            ("zh", "先导口"),
            ("de", "Steueranschluss"),
            ("es", "Puerto piloto"),
            ("fr", "Orifice pilote"),
            ("ja", "パイロットポート"),
            ("ko", "파일럿 포트"),
        ]),
    );
    translation_map.set_translation_key(
        "Piston area",
        HashMap::from([
            ("en", "Piston area"),
            ("zh", "活塞面积"),
            ("de", "Kolbenfläche"),
            ("es", "Área del pistón"),
            ("fr", "Surface du piston"),
            ("ja", "ピストン面積"),
            ("ko", "피스톤 면적"),
        ]),
    );
    translation_map.set_translation_key(
        "Piston area 1",
        HashMap::from([
            ("en", "Piston area 1"),
            ("zh", "活塞面积1"),
            ("de", "Kolbenfläche 1"),
            ("es", "Área del pistón 1"),
            ("fr", "Surface du piston 1"),
            ("ja", "ピストン面積1"),
            ("ko", "피스톤 면적 1"),
        ]),
    );
    translation_map.set_translation_key(
        "Piston area 2",
        HashMap::from([
            ("en", "Piston area 2"),
            ("zh", "活塞面积2"),
            ("de", "Kolbenfläche 2"),
            ("es", "Área del pistón 2"),
            ("fr", "Surface du piston 2"),
            ("ja", "ピストン面積2"),
            ("ko", "피스톤 면적 2"),
        ]),
    );
    translation_map.set_translation_key(
        "Plain column-wise CSV",
        HashMap::from([
            ("en", "Plain column-wise CSV"),
            ("zh", "普通按列CSV"),
            ("de", "Einfaches spaltenweises CSV"),
            ("es", "CSV columnar simple"),
            ("fr", "CSV simple par colonnes"),
            ("ja", "単純列方向CSV"),
            ("ko", "일반 열방향 CSV"),
        ]),
    );
    translation_map.set_translation_key(
        "Plain row-wise CSV",
        HashMap::from([
            ("en", "Plain row-wise CSV"),
            ("zh", "普通按行CSV"),
            ("de", "Einfaches zeilenweises CSV"),
            ("es", "CSV filar simple"),
            ("fr", "CSV simple par lignes"),
            ("ja", "単純行方向CSV"),
            ("ko", "일반 행방향 CSV"),
        ]),
    );
    translation_map.set_translation_key(
        "Polytropic exponent",
        HashMap::from([
            ("en", "Polytropic exponent"),
            ("zh", "多变指数"),
            ("de", "Polytropenexponent"),
            ("es", "Exponente politrópico"),
            ("fr", "Exposant polytropique"),
            ("ja", "ポリトロープ指数"),
            ("ko", "폴리트로픽 지수"),
        ]),
    );
    translation_map.set_translation_key(
        "Poppet diameter",
        HashMap::from([
            ("en", "Poppet diameter"),
            ("zh", "锥阀直径"),
            ("de", "Kegeldurchmesser"),
            ("es", "Diámetro del obturador"),
            ("fr", "Diamètre du clapet"),
            ("ja", "ポペット径"),
            ("ko", "포핏 직경"),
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
        "Precharge pressure",
        HashMap::from([
            ("en", "Precharge pressure"),
            ("zh", "预充压力"),
            ("de", "Vorladedruck"),
            ("es", "Presión de precarga"),
            ("fr", "Pression de précharge"),
            ("ja", "予圧圧力"),
            ("ko", "예비 충전 압력"),
        ]),
    );
    translation_map.set_translation_key(
        "Preload force",
        HashMap::from([
            ("en", "Preload force"),
            ("zh", "预紧力"),
            ("de", "Vorspannkraft"),
            ("es", "Fuerza de precarga"),
            ("fr", "Force de précharge"),
            ("ja", "予圧荷重"),
            ("ko", "예압력"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure",
        HashMap::from([
            ("en", "Pressure"),
            ("zh", "压力"),
            ("de", "Druck"),
            ("es", "Presión"),
            ("fr", "Pression"),
            ("ja", "圧力"),
            ("ko", "압력"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure differential",
        HashMap::from([
            ("en", "Pressure differential"),
            ("zh", "压差"),
            ("de", "Druckdifferenz"),
            ("es", "Diferencia de presión"),
            ("fr", "Différence de pression"),
            ("ja", "圧力差"),
            ("ko", "압력 차"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure-flow coefficient",
        HashMap::from([
            ("en", "Pressure-flow coefficient"),
            ("zh", "压力-流量系数"),
            ("de", "Druck-Fluss-Koeffizient"),
            ("es", "Coeficiente presión-flujo"),
            ("fr", "Coefficient pression-débit"),
            ("ja", "圧力-流量係数"),
            ("ko", "압력-유량 계수"),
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
        "Rectangular sliding window",
        HashMap::from([
            ("en", "Rectangular sliding window"),
            ("zh", "矩形滑动窗口"),
            ("de", "Rechteckiges gleitendes Fenster"),
            ("es", "Ventana deslizante rectangular"),
            ("fr", "Fenêtre glissante rectangulaire"),
            ("ja", "長方形スライディングウィンドウ"),
            ("ko", "직사각형 슬라이딩 창"),
        ]),
    );
    translation_map.set_translation_key(
        "Random seed",
        HashMap::from([
            ("en", "Random seed"),
            ("zh", "随机种子"),
            ("de", "Zufallsstartwert"),
            ("es", "Semilla aleatoria"),
            ("fr", "Graine aléatoire"),
            ("ja", "乱数シード"),
            ("ko", "난수 시드"),
        ]),
    );
    translation_map.set_translation_key(
        "Reduces downstream hydraulic pressure to the configured reference pressure.",
        HashMap::from([
            ("en", "Reduces downstream hydraulic pressure to the configured reference pressure."),
            ("zh", "将下游液压压力降低至配置的参考压力。"),
            ("de", "Mindert den nachgelagerten Hydraulikdruck auf den konfigurierten Referenzdruck."),
            ("es", "Reduce la presión hidráulica aguas abajo hasta la presión de referencia configurada."),
            ("fr", "Réduit la pression hydraulique en aval à la pression de référence configurée."),
            ("ja", "下流の油圧を設定された基準圧力まで減圧します。"),
            ("ko", "하류 유압을 설정된 기준 압력으로 낮춥니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Reference pressure",
        HashMap::from([
            ("en", "Reference pressure"),
            ("zh", "参考压力"),
            ("de", "Referenzdruck"),
            ("es", "Presión de referencia"),
            ("fr", "Pression de référence"),
            ("ja", "基準圧力"),
            ("ko", "기준 압력"),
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
        "Restrictor coefficient",
        HashMap::from([
            ("en", "Restrictor coefficient"),
            ("zh", "节流器系数"),
            ("de", "Blenden-Koeffizient"),
            ("es", "Coeficiente de restricción"),
            ("fr", "Coefficient de restriction"),
            ("ja", "制限器係数"),
            ("ko", "제한기 계수"),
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
        "Routes a Petri-net token to one of two branches based on scalar event inputs.",
        HashMap::from([
            ("en", "Routes a Petri-net token to one of two branches based on scalar event inputs."),
            ("zh", "根据标量事件输入将Petri网令牌路由到两个分支之一。"),
            ("de", "Leitet ein Petrinetz-Token abhängig von skalaren Ereigniseingängen an einen von zwei Zweigen."),
            ("es", "Dirige un token de red de Petri a una de dos ramas según las entradas de eventos escalares."),
            ("fr", "Achemine un jeton de réseau de Petri vers l'une des deux branches selon des entrées d'événement scalaires."),
            ("ja", "スカラーイベント入力に応じてペトリネットトークンを2つの分岐のいずれかに送ります。"),
            ("ko", "스칼라 이벤트 입력에 따라 페트리 넷 토큰을 두 분기 중 하나로 전달합니다."),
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
        "Specific heat capacity",
        HashMap::from([
            ("en", "Specific heat capacity"),
            ("zh", "比热容"),
            ("de", "Spezifische Wärmekapazität"),
            ("es", "Capacidad calorífica específica"),
            ("fr", "Chaleur massique"),
            ("ja", "比熱"),
            ("ko", "비열"),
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
        "Splits a Petri-net token into multiple concurrent branches when triggered.",
        HashMap::from([
            ("en", "Splits a Petri-net token into multiple concurrent branches when triggered."),
            ("zh", "触发时将Petri网令牌拆分为多个并发分支。"),
            ("de", "Teilt ein Petrinetz-Token bei Auslösung in mehrere parallele Zweige."),
            ("es", "Divide un token de red de Petri en múltiples ramas concurrentes cuando se activa."),
            ("fr", "Divise un jeton de réseau de Petri en plusieurs branches concurrentes lors du déclenchement."),
            ("ja", "トリガ時にペトリネットトークンを複数の並列分岐に分割します。"),
            ("ko", "트리거 시 페트리 넷 토큰을 여러 동시 분기로 분할합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Splits a Petri-net token into two concurrent branches when triggered.",
        HashMap::from([
            ("en", "Splits a Petri-net token into two concurrent branches when triggered."),
            ("zh", "触发时将Petri网令牌拆分为两个并发分支。"),
            ("de", "Teilt ein Petrinetz-Token bei Auslösung in zwei parallele Zweige."),
            ("es", "Divide un token de red de Petri en dos ramas concurrentes cuando se activa."),
            ("fr", "Divise un jeton de réseau de Petri en deux branches concurrentes lors du déclenchement."),
            ("ja", "トリガ時にペトリネットトークンを2つの並列分岐に分割します。"),
            ("ko", "트리거 시 페트리 넷 토큰을 두 개의 동시 분기로 분할합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Spool diameter",
        HashMap::from([
            ("en", "Spool diameter"),
            ("zh", "阀芯直径"),
            ("de", "Schieberdurchmesser"),
            ("es", "Diámetro del carrete"),
            ("fr", "Diamètre du tiroir"),
            ("ja", "スプール径"),
            ("ko", "스풀 직경"),
        ]),
    );
    translation_map.set_translation_key(
        "Spool position",
        HashMap::from([
            ("en", "Spool position"),
            ("zh", "阀芯位置"),
            ("de", "Schieberposition"),
            ("es", "Posición del carrete"),
            ("fr", "Position du tiroir"),
            ("ja", "スプール位置"),
            ("ko", "스풀 위치"),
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
        "Stop message",
        HashMap::from([
            ("en", "Stop message"),
            ("zh", "停止消息"),
            ("de", "Stoppmeldung"),
            ("es", "Mensaje de detención"),
            ("fr", "Message d'arrêt"),
            ("ja", "停止メッセージ"),
            ("ko", "중지 메시지"),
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
        "Stops the simulation when the input satisfies the selected comparison with the threshold.",
        HashMap::from([
            ("en", "Stops the simulation when the input satisfies the selected comparison with the threshold."),
            ("zh", "当输入值满足与阈值的所选比较条件时，停止仿真。"),
            ("de", "Beendet die Simulation, wenn der Eingangswert die gewählte Vergleichsbedingung zum Schwellenwert erfüllt."),
            ("es", "Detiene la simulación cuando la entrada cumple la condición de comparación seleccionada con el umbral."),
            ("fr", "Arrête la simulation lorsque l'entrée satisfait la condition de comparaison choisie avec le seuil."),
            ("ja", "入力値がしきい値との選択された比較条件を満たすと、シミュレーションを停止する。"),
            ("ko", "입력값이 임계값과의 선택된 비교 조건을 만족하면 시뮬레이션을 중지한다."),
        ]),
    );
    translation_map.set_translation_key(
        "Stroke",
        HashMap::from([
            ("en", "Stroke"),
            ("zh", "行程"),
            ("de", "Hub"),
            ("es", "Carrera"),
            ("fr", "Course"),
            ("ja", "ストローク"),
            ("ko", "스트로크"),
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
        "Supply port",
        HashMap::from([
            ("en", "Supply port"),
            ("zh", "供油口"),
            ("de", "Versorgungsanschluss"),
            ("es", "Puerto de suministro"),
            ("fr", "Orifice d'alimentation"),
            ("ja", "供給ポート"),
            ("ko", "공급 포트"),
        ]),
    );
    translation_map.set_translation_key(
        "Synchronizes multiple concurrent Petri-net branches into a single output token.",
        HashMap::from([
            ("en", "Synchronizes multiple concurrent Petri-net branches into a single output token."),
            ("zh", "将多个并发Petri网分支同步为单个输出令牌。"),
            ("de", "Synchronisiert mehrere parallele Petrinetz-Zweige zu einem einzelnen Ausgangstoken."),
            ("es", "Sincroniza múltiples ramas concurrentes de red de Petri en un único token de salida."),
            ("fr", "Synchronise plusieurs branches concurrentes de réseau de Petri en un seul jeton de sortie."),
            ("ja", "複数の並列ペトリネット分岐を単一の出力トークンに同期します。"),
            ("ko", "여러 동시 페트리 넷 분기를 단일 출력 토큰으로 동기화합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Synchronizes two concurrent Petri-net branches into a single output token.",
        HashMap::from([
            ("en", "Synchronizes two concurrent Petri-net branches into a single output token."),
            ("zh", "将两个并发Petri网分支同步为单个输出令牌。"),
            ("de", "Synchronisiert zwei parallele Petrinetz-Zweige zu einem einzelnen Ausgangstoken."),
            ("es", "Sincroniza dos ramas concurrentes de red de Petri en un único token de salida."),
            ("fr", "Synchronise deux branches concurrentes de réseau de Petri en un seul jeton de sortie."),
            ("ja", "2つの並列ペトリネット分岐を単一の出力トークンに同期します。"),
            ("ko", "두 개의 동시 페트리 넷 분기를 단일 출력 토큰으로 동기화합니다."),
        ]),
    );
    translation_map.set_translation_key(
        "Tank port",
        HashMap::from([
            ("en", "Tank port"),
            ("zh", "回油口"),
            ("de", "Tankanschluss"),
            ("es", "Puerto de tanque"),
            ("fr", "Orifice de réservoir"),
            ("ja", "タンクポート"),
            ("ko", "탱크 포트"),
        ]),
    );
    translation_map.set_translation_key(
        "Temperature",
        HashMap::from([
            ("en", "Temperature"),
            ("zh", "温度"),
            ("de", "Temperatur"),
            ("es", "Temperatura"),
            ("fr", "Température"),
            ("ja", "温度"),
            ("ko", "온도"),
        ]),
    );
    translation_map.set_translation_key(
        "Terminates a Petri-net token when the event input triggers.",
        HashMap::from([
            (
                "en",
                "Terminates a Petri-net token when the event input triggers.",
            ),
            ("zh", "当事件输入触发时终止Petri网令牌。"),
            (
                "de",
                "Beendet ein Petrinetz-Token, wenn der Ereigniseingang auslöst.",
            ),
            (
                "es",
                "Finaliza un token de red de Petri cuando se dispara la entrada de evento.",
            ),
            (
                "fr",
                "Termine un jeton de réseau de Petri lorsque l'entrée d'événement se déclenche.",
            ),
            (
                "ja",
                "イベント入力がトリガされるとペトリネットトークンを終了します。",
            ),
            (
                "ko",
                "이벤트 입력이 트리거될 때 페트리 넷 토큰을 종료합니다.",
            ),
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
        "Third input",
        HashMap::from([
            ("en", "Third input"),
            ("zh", "第三输入"),
            ("de", "Dritter Eingang"),
            ("es", "Tercera entrada"),
            ("fr", "Troisième entrée"),
            ("ja", "第3入力"),
            ("ko", "세 번째 입력"),
        ]),
    );
    translation_map.set_translation_key(
        "Threshold",
        HashMap::from([
            ("en", "Threshold"),
            ("zh", "阈值"),
            ("de", "Schwellenwert"),
            ("es", "Umbral"),
            ("fr", "Seuil"),
            ("ja", "しきい値"),
            ("ko", "임계값"),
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
        "Tolerance",
        HashMap::from([
            ("en", "Tolerance"),
            ("zh", "容差"),
            ("de", "Toleranz"),
            ("es", "Tolerancia"),
            ("fr", "Tolérance"),
            ("ja", "許容差"),
            ("ko", "공차"),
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
        "Transfers a Petri-net token between two states when the event input triggers.",
        HashMap::from([
            ("en", "Transfers a Petri-net token between two states when the event input triggers."),
            ("zh", "当事件输入触发时在两个状态之间传递Petri网令牌。"),
            ("de", "Überträgt ein Petrinetz-Token zwischen zwei Zuständen, wenn der Ereigniseingang auslöst."),
            ("es", "Transfiere un token de red de Petri entre dos estados cuando se dispara la entrada de evento."),
            ("fr", "Transfère un jeton de réseau de Petri entre deux états lorsque l'entrée d'événement se déclenche."),
            ("ja", "イベント入力がトリガされると2つの状態間でペトリネットトークンを転送します。"),
            ("ko", "이벤트 입력이 트리거될 때 두 상태 간에 페트리 넷 토큰을 전달합니다."),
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
        "Variable alias",
        HashMap::from([
            ("en", "Variable alias"),
            ("zh", "变量别名"),
            ("de", "Variablenalias"),
            ("es", "Alias de variable"),
            ("fr", "Alias de variable"),
            ("ja", "変数の別名"),
            ("ko", "변수 별칭"),
        ]),
    );
    translation_map.set_translation_key(
        "Variable name",
        HashMap::from([
            ("en", "Variable name"),
            ("zh", "变量名"),
            ("de", "Variablenname"),
            ("es", "Nombre de variable"),
            ("fr", "Nom de variable"),
            ("ja", "変数名"),
            ("ko", "변수 이름"),
        ]),
    );
    translation_map.set_translation_key(
        "Variable unit",
        HashMap::from([
            ("en", "Variable unit"),
            ("zh", "变量单位"),
            ("de", "Variableneinheit"),
            ("es", "Unidad de variable"),
            ("fr", "Unité de variable"),
            ("ja", "変数の単位"),
            ("ko", "변수 단위"),
        ]),
    );
    translation_map.set_translation_key(
        "Variance ratio test (F-test)",
        HashMap::from([
            ("en", "Variance ratio test (F-test)"),
            ("zh", "方差比检验（F检验）"),
            ("de", "Varianzverhältnis-Test (F-Test)"),
            ("es", "Prueba de razón de varianzas (prueba F)"),
            ("fr", "Test de rapport de variance (test F)"),
            ("ja", "分散比検定（F検定）"),
            ("ko", "분산비 검정(F 검정)"),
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
        "W",
        HashMap::from([
            ("en", "W"),
            ("zh", "W"),
            ("de", "W"),
            ("es", "W"),
            ("fr", "W"),
            ("ja", "W"),
            ("ko", "W"),
        ]),
    );
    translation_map.set_translation_key(
        "Window length",
        HashMap::from([
            ("en", "Window length"),
            ("zh", "窗口长度"),
            ("de", "Fensterlänge"),
            ("es", "Longitud de ventana"),
            ("fr", "Longueur de fenêtre"),
            ("ja", "ウィンドウ長"),
            ("ko", "창 길이"),
        ]),
    );
    translation_map.set_translation_key(
        "Work port A",
        HashMap::from([
            ("en", "Work port A"),
            ("zh", "工作口 A"),
            ("de", "Arbeitsanschluss A"),
            ("es", "Puerto de trabajo A"),
            ("fr", "Orifice de travail A"),
            ("ja", "作業ポート A"),
            ("ko", "작업 포트 A"),
        ]),
    );
    translation_map.set_translation_key(
        "Work port B",
        HashMap::from([
            ("en", "Work port B"),
            ("zh", "工作口 B"),
            ("de", "Arbeitsanschluss B"),
            ("es", "Puerto de trabajo B"),
            ("fr", "Orifice de travail B"),
            ("ja", "作業ポート B"),
            ("ko", "작업 포트 B"),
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
