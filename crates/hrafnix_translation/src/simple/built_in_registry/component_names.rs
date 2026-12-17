//! Built-in component names use their English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for built-in component names.
#[allow(clippy::too_many_lines)] // Flat catalog table; grows with the built-in component set.
pub(super) fn add_component_names_translation_map(
    translation_map: &mut SharedStringTranslationMap,
) {
    translation_map.set_translation_key(
        "1D lookup table",
        HashMap::from([
            ("en", "1D lookup table"),
            ("zh", "一维查找表"),
            ("de", "1D-Nachschlagetabelle"),
            ("es", "Tabla de búsqueda 1D"),
            ("fr", "Table de correspondance 1D"),
            ("ja", "1次元ルックアップテーブル"),
            ("ko", "1차원 룩업 테이블"),
        ]),
    );
    translation_map.set_translation_key(
        "2/2 directional valve",
        HashMap::from([
            ("en", "2/2 directional valve"),
            ("zh", "二位二通换向阀"),
            ("de", "2/2-Wegeventil"),
            ("es", "Válvula direccional 2/2"),
            ("fr", "Distributeur 2/2"),
            ("ja", "2/2方向制御弁"),
            ("ko", "2/2 방향 제어 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "2/2 poppet valve",
        HashMap::from([
            ("en", "2/2 poppet valve"),
            ("zh", "二通插装阀"),
            ("de", "2/2-Sitzventil"),
            ("es", "Válvula de asiento 2/2"),
            ("fr", "Valve à clapet 2/2"),
            ("ja", "2/2ポペット弁"),
            ("ko", "2/2 포핏 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "2/2 proportional valve",
        HashMap::from([
            ("en", "2/2 proportional valve"),
            ("zh", "二通比例阀"),
            ("de", "2/2-Proportionalventil"),
            ("es", "Válvula proporcional 2/2"),
            ("fr", "Vanne proportionnelle 2/2"),
            ("ja", "2/2比例弁"),
            ("ko", "2/2 비례 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "2D lookup table",
        HashMap::from([
            ("en", "2D lookup table"),
            ("zh", "二维查找表"),
            ("de", "2D-Nachschlagetabelle"),
            ("es", "Tabla de búsqueda 2D"),
            ("fr", "Table de correspondance 2D"),
            ("ja", "2次元ルックアップテーブル"),
            ("ko", "2차원 룩업 테이블"),
        ]),
    );
    translation_map.set_translation_key(
        "3/2 directional valve",
        HashMap::from([
            ("en", "3/2 directional valve"),
            ("zh", "二位三通换向阀"),
            ("de", "3/2-Wegeventil"),
            ("es", "Válvula direccional 3/2"),
            ("fr", "Distributeur 3/2"),
            ("ja", "3/2方向制御弁"),
            ("ko", "3/2 방향 제어 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "3/3 proportional valve",
        HashMap::from([
            ("en", "3/3 proportional valve"),
            ("zh", "三位三通比例阀"),
            ("de", "3/3-Proportionalventil"),
            ("es", "Válvula proporcional 3/3"),
            ("fr", "Vanne proportionnelle 3/3"),
            ("ja", "3/3比例弁"),
            ("ko", "3/3 비례 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "3D lookup table",
        HashMap::from([
            ("en", "3D lookup table"),
            ("zh", "三维查找表"),
            ("de", "3D-Nachschlagetabelle"),
            ("es", "Tabla de búsqueda 3D"),
            ("fr", "Table de correspondance 3D"),
            ("ja", "3次元ルックアップテーブル"),
            ("ko", "3차원 룩업 테이블"),
        ]),
    );
    translation_map.set_translation_key(
        "4/2 directional valve",
        HashMap::from([
            ("en", "4/2 directional valve"),
            ("zh", "二位四通换向阀"),
            ("de", "4/2-Wegeventil"),
            ("es", "Válvula direccional 4/2"),
            ("fr", "Distributeur 4/2"),
            ("ja", "4/2方向制御弁"),
            ("ko", "4/2 방향 제어 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "4/2 proportional valve",
        HashMap::from([
            ("en", "4/2 proportional valve"),
            ("zh", "二位四通比例阀"),
            ("de", "4/2-Proportionalventil"),
            ("es", "Válvula proporcional 4/2"),
            ("fr", "Vanne proportionnelle 4/2"),
            ("ja", "4/2比例弁"),
            ("ko", "4/2 비례 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "4/3 load-sensing valve",
        HashMap::from([
            ("en", "4/3 load-sensing valve"),
            ("zh", "三位四通负载敏感阀"),
            ("de", "4/3-Load-Sensing-Ventil"),
            ("es", "Válvula 4/3 con detección de carga"),
            ("fr", "Vanne 4/3 à détection de charge"),
            ("ja", "4/3ロードセンシング弁"),
            ("ko", "4/3 부하 감지 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "4/3 proportional valve",
        HashMap::from([
            ("en", "4/3 proportional valve"),
            ("zh", "三位四通比例阀"),
            ("de", "4/3-Proportionalventil"),
            ("es", "Válvula proporcional 4/3"),
            ("fr", "Vanne proportionnelle 4/3"),
            ("ja", "4/3比例弁"),
            ("ko", "4/3 비례 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "AC machine",
        HashMap::from([
            ("en", "AC machine"),
            ("zh", "交流电机"),
            ("de", "Drehstrommaschine"),
            ("es", "Máquina de CA"),
            ("fr", "Machine à courant alternatif"),
            ("ja", "交流機"),
            ("ko", "교류 전동기"),
        ]),
    );
    translation_map.set_translation_key(
        "Absolute value",
        HashMap::from([
            ("en", "Absolute value"),
            ("zh", "绝对值"),
            ("de", "Absolutwert"),
            ("es", "Valor absoluto"),
            ("fr", "Valeur absolue"),
            ("ja", "絶対値"),
            ("ko", "절대값"),
        ]),
    );
    translation_map.set_translation_key(
        "Action state",
        HashMap::from([
            ("en", "Action state"),
            ("zh", "动作状态"),
            ("de", "Aktionszustand"),
            ("es", "Estado de acción"),
            ("fr", "État d'action"),
            ("ja", "アクション状態"),
            ("ko", "동작 상태"),
        ]),
    );
    translation_map.set_translation_key(
        "Add",
        HashMap::from([
            ("en", "Add"),
            ("zh", "加法"),
            ("de", "Addition"),
            ("es", "Suma"),
            ("fr", "Addition"),
            ("ja", "加算"),
            ("ko", "덧셈"),
        ]),
    );
    translation_map.set_translation_key(
        "Additive noise",
        HashMap::from([
            ("en", "Additive noise"),
            ("zh", "加性噪声"),
            ("de", "Additives Rauschen"),
            ("es", "Ruido aditivo"),
            ("fr", "Bruit additif"),
            ("ja", "加算ノイズ"),
            ("ko", "가산 잡음"),
        ]),
    );
    translation_map.set_translation_key(
        "And",
        HashMap::from([
            ("en", "And"),
            ("zh", "与"),
            ("de", "Und"),
            ("es", "Y"),
            ("fr", "Et"),
            ("ja", "AND"),
            ("ko", "AND"),
        ]),
    );
    translation_map.set_translation_key(
        "Angle sensor",
        HashMap::from([
            ("en", "Angle sensor"),
            ("zh", "角度传感器"),
            ("de", "Winkelsensor"),
            ("es", "Sensor de ángulo"),
            ("fr", "Capteur d'angle"),
            ("ja", "角度センサー"),
            ("ko", "각도 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Angle source",
        HashMap::from([
            ("en", "Angle source"),
            ("zh", "角度源"),
            ("de", "Winkelquelle"),
            ("es", "Fuente de ángulo"),
            ("fr", "Source d'angle"),
            ("ja", "角度源"),
            ("ko", "각도 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Angular velocity sensor",
        HashMap::from([
            ("en", "Angular velocity sensor"),
            ("zh", "角速度传感器"),
            ("de", "Winkelgeschwindigkeitssensor"),
            ("es", "Sensor de velocidad angular"),
            ("fr", "Capteur de vitesse angulaire"),
            ("ja", "角速度センサー"),
            ("ko", "각속도 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Angular velocity source",
        HashMap::from([
            ("en", "Angular velocity source"),
            ("zh", "角速度源"),
            ("de", "Winkelgeschwindigkeitsquelle"),
            ("es", "Fuente de velocidad angular"),
            ("fr", "Source de vitesse angulaire"),
            ("ja", "角速度源"),
            ("ko", "각속도 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Arccosine",
        HashMap::from([
            ("en", "Arccosine"),
            ("zh", "反余弦"),
            ("de", "Arkuskosinus"),
            ("es", "Arcocoseno"),
            ("fr", "Arc cosinus"),
            ("ja", "逆余弦"),
            ("ko", "아크코사인"),
        ]),
    );
    translation_map.set_translation_key(
        "Arcsine",
        HashMap::from([
            ("en", "Arcsine"),
            ("zh", "反正弦"),
            ("de", "Arkussinus"),
            ("es", "Arcoseno"),
            ("fr", "Arc sinus"),
            ("ja", "逆正弦"),
            ("ko", "아크사인"),
        ]),
    );
    translation_map.set_translation_key(
        "Arctangent",
        HashMap::from([
            ("en", "Arctangent"),
            ("zh", "反正切"),
            ("de", "Arkustangens"),
            ("es", "Arcotangente"),
            ("fr", "Arc tangente"),
            ("ja", "逆正接"),
            ("ko", "아크탄젠트"),
        ]),
    );
    translation_map.set_translation_key(
        "Ball screw",
        HashMap::from([
            ("en", "Ball screw"),
            ("zh", "滚珠丝杠"),
            ("de", "Kugelumlaufspindel"),
            ("es", "Husillo de bolas"),
            ("fr", "Sillet à billes"),
            ("ja", "ボールねじ"),
            ("ko", "볼 스크루"),
        ]),
    );
    translation_map.set_translation_key(
        "Base-10 logarithm",
        HashMap::from([
            ("en", "Base-10 logarithm"),
            ("zh", "常用对数"),
            ("de", "Dekadischer Logarithmus"),
            ("es", "Logaritmo en base 10"),
            ("fr", "Logarithme décimal"),
            ("ja", "常用対数"),
            ("ko", "상용로그"),
        ]),
    );
    translation_map.set_translation_key(
        "Battery",
        HashMap::from([
            ("en", "Battery"),
            ("zh", "电池"),
            ("de", "Batterie"),
            ("es", "Batería"),
            ("fr", "Batterie"),
            ("ja", "電池"),
            ("ko", "배터리"),
        ]),
    );
    translation_map.set_translation_key(
        "Capacitance",
        HashMap::from([
            ("en", "Capacitance"),
            ("zh", "电容"),
            ("de", "Kapazität"),
            ("es", "Capacitancia"),
            ("fr", "Capacité"),
            ("ja", "電気容量"),
            ("ko", "정전용량"),
        ]),
    );
    translation_map.set_translation_key(
        "Ceiling",
        HashMap::from([
            ("en", "Ceiling"),
            ("zh", "向上取整"),
            ("de", "Aufrunden"),
            ("es", "Techo"),
            ("fr", "Partie entière supérieure"),
            ("ja", "切り上げ"),
            ("ko", "올림"),
        ]),
    );
    translation_map.set_translation_key(
        "Centrifugal pump",
        HashMap::from([
            ("en", "Centrifugal pump"),
            ("zh", "离心泵"),
            ("de", "Kreiselpumpe"),
            ("es", "Bomba centrífuga"),
            ("fr", "Pompe centrifuge"),
            ("ja", "遠心ポンプ"),
            ("ko", "원심 펌프"),
        ]),
    );
    translation_map.set_translation_key(
        "Check valve",
        HashMap::from([
            ("en", "Check valve"),
            ("zh", "单向阀"),
            ("de", "Rückschlagventil"),
            ("es", "Válvula de retención"),
            ("fr", "Clapet de retenue"),
            ("ja", "逆止弁"),
            ("ko", "체크 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Constant",
        HashMap::from([
            ("en", "Constant"),
            ("zh", "常量"),
            ("de", "Konstante"),
            ("es", "Constante"),
            ("fr", "Constante"),
            ("ja", "定数"),
            ("ko", "상수"),
        ]),
    );
    translation_map.set_translation_key(
        "Cosine",
        HashMap::from([
            ("en", "Cosine"),
            ("zh", "余弦"),
            ("de", "Kosinus"),
            ("es", "Coseno"),
            ("fr", "Cosinus"),
            ("ja", "余弦"),
            ("ko", "코사인"),
        ]),
    );
    translation_map.set_translation_key(
        "Counter",
        HashMap::from([
            ("en", "Counter"),
            ("zh", "计数器"),
            ("de", "Zähler"),
            ("es", "Contador"),
            ("fr", "Compteur"),
            ("ja", "カウンタ"),
            ("ko", "카운터"),
        ]),
    );
    translation_map.set_translation_key(
        "Current controller",
        HashMap::from([
            ("en", "Current controller"),
            ("zh", "电流控制器"),
            ("de", "Stromregler"),
            ("es", "Controlador de corriente"),
            ("fr", "Contrôleur de courant"),
            ("ja", "電流制御器"),
            ("ko", "전류 제어기"),
        ]),
    );
    translation_map.set_translation_key(
        "Current sensor",
        HashMap::from([
            ("en", "Current sensor"),
            ("zh", "电流传感器"),
            ("de", "Stromsensor"),
            ("es", "Sensor de corriente"),
            ("fr", "Capteur de courant"),
            ("ja", "電流センサー"),
            ("ko", "전류 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Current source",
        HashMap::from([
            ("en", "Current source"),
            ("zh", "电流源"),
            ("de", "Stromquelle"),
            ("es", "Fuente de corriente"),
            ("fr", "Source de courant"),
            ("ja", "電流源"),
            ("ko", "전류 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Cylinder",
        HashMap::from([
            ("en", "Cylinder"),
            ("zh", "液压缸"),
            ("de", "Hydraulikzylinder"),
            ("es", "Cilindro hidráulico"),
            ("fr", "Vérin hydraulique"),
            ("ja", "油圧シリンダ"),
            ("ko", "유압 실린더"),
        ]),
    );
    translation_map.set_translation_key(
        "Dead zone",
        HashMap::from([
            ("en", "Dead zone"),
            ("zh", "死区"),
            ("de", "Totzone"),
            ("es", "Zona muerta"),
            ("fr", "Zone morte"),
            ("ja", "デッドゾーン"),
            ("ko", "데드존"),
        ]),
    );
    translation_map.set_translation_key(
        "Decision node",
        HashMap::from([
            ("en", "Decision node"),
            ("zh", "决策节点"),
            ("de", "Entscheidungsknoten"),
            ("es", "Nodo de decisión"),
            ("fr", "Nœud de décision"),
            ("ja", "分岐ノード"),
            ("ko", "결정 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Differential pressure sensor",
        HashMap::from([
            ("en", "Differential pressure sensor"),
            ("zh", "压差传感器"),
            ("de", "Differenzdrucksensor"),
            ("es", "Sensor de presión diferencial"),
            ("fr", "Capteur de pression différentielle"),
            ("ja", "差圧センサー"),
            ("ko", "차압 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Divide",
        HashMap::from([
            ("en", "Divide"),
            ("zh", "除法"),
            ("de", "Division"),
            ("es", "División"),
            ("fr", "Division"),
            ("ja", "除算"),
            ("ko", "나눗셈"),
        ]),
    );
    translation_map.set_translation_key(
        "Dual route",
        HashMap::from([
            ("en", "Dual route"),
            ("zh", "双路路由"),
            ("de", "Zweifach-Verteiler"),
            ("es", "Ruta doble"),
            ("fr", "Routage double"),
            ("ja", "2系統ルート"),
            ("ko", "이중 라우트"),
        ]),
    );
    translation_map.set_translation_key(
        "Electric motor with gear",
        HashMap::from([
            ("en", "Electric motor with gear"),
            ("zh", "带齿轮电动机"),
            ("de", "Elektromotor mit Getriebe"),
            ("es", "Motor eléctrico con engranaje"),
            ("fr", "Moteur électrique avec engrenage"),
            ("ja", "ギア付き電動モータ"),
            ("ko", "기어 부착 전기 모터"),
        ]),
    );
    translation_map.set_translation_key(
        "Electric node sensor",
        HashMap::from([
            ("en", "Electric node sensor"),
            ("zh", "电节点传感器"),
            ("de", "Elektrischer Knotensensor"),
            ("es", "Sensor de nodo eléctrico"),
            ("fr", "Capteur de nœud électrique"),
            ("ja", "電気ノードセンサー"),
            ("ko", "전기 노드 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Energy flow sensor",
        HashMap::from([
            ("en", "Energy flow sensor"),
            ("zh", "能量流传感器"),
            ("de", "Energieflusssensor"),
            ("es", "Sensor de flujo de energía"),
            ("fr", "Capteur de flux d'énergie"),
            ("ja", "エネルギー流センサー"),
            ("ko", "에너지 흐름 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Exponential",
        HashMap::from([
            ("en", "Exponential"),
            ("zh", "指数"),
            ("de", "Exponentialfunktion"),
            ("es", "Exponencial"),
            ("fr", "Exponentielle"),
            ("ja", "指数関数"),
            ("ko", "지수"),
        ]),
    );
    translation_map.set_translation_key(
        "Final node",
        HashMap::from([
            ("en", "Final node"),
            ("zh", "终止节点"),
            ("de", "Endknoten"),
            ("es", "Nodo final"),
            ("fr", "Nœud final"),
            ("ja", "終了ノード"),
            ("ko", "종료 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Final transition",
        HashMap::from([
            ("en", "Final transition"),
            ("zh", "终止转换"),
            ("de", "Endübergang"),
            ("es", "Transición final"),
            ("fr", "Transition finale"),
            ("ja", "終了遷移"),
            ("ko", "종료 전이"),
        ]),
    );
    translation_map.set_translation_key(
        "First-order high-pass filter",
        HashMap::from([
            ("en", "First-order high-pass filter"),
            ("zh", "一阶高通滤波器"),
            ("de", "Hochpassfilter erster Ordnung"),
            ("es", "Filtro paso alto de primer orden"),
            ("fr", "Filtre passe-haut du premier ordre"),
            ("ja", "1次ハイパスフィルタ"),
            ("ko", "1차 고역 통과 필터"),
        ]),
    );
    translation_map.set_translation_key(
        "First-order low-pass filter",
        HashMap::from([
            ("en", "First-order low-pass filter"),
            ("zh", "一阶低通滤波器"),
            ("de", "Tiefpass erster Ordnung"),
            ("es", "Filtro pasa bajos de primer orden"),
            ("fr", "Filtre passe-bas du premier ordre"),
            ("ja", "一次ローパスフィルタ"),
            ("ko", "1차 저역 통과 필터"),
        ]),
    );
    translation_map.set_translation_key(
        "First-order transfer function",
        HashMap::from([
            ("en", "First-order transfer function"),
            ("zh", "一阶传递函数"),
            ("de", "Transferfunktion erster Ordnung"),
            ("es", "Función de transferencia de primer orden"),
            ("fr", "Fonction de transfert du premier ordre"),
            ("ja", "一次伝達関数"),
            ("ko", "1차 전달함수"),
        ]),
    );
    translation_map.set_translation_key(
        "Fixed support",
        HashMap::from([
            ("en", "Fixed support"),
            ("zh", "固定支座"),
            ("de", "Festlager"),
            ("es", "Soporte fijo"),
            ("fr", "Support fixe"),
            ("ja", "固定支持"),
            ("ko", "고정 지지대"),
        ]),
    );
    translation_map.set_translation_key(
        "Fixed-displacement motor",
        HashMap::from([
            ("en", "Fixed-displacement motor"),
            ("zh", "定量马达"),
            ("de", "Motor mit fester Verdrängung"),
            ("es", "Motor de desplazamiento fijo"),
            ("fr", "Moteur à cylindrée fixe"),
            ("ja", "固定変位モータ"),
            ("ko", "고정 배량 모터"),
        ]),
    );
    translation_map.set_translation_key(
        "Fixed-displacement pump",
        HashMap::from([
            ("en", "Fixed-displacement pump"),
            ("zh", "定量泵"),
            ("de", "Pumpe mit fester Verdrängung"),
            ("es", "Bomba de desplazamiento fijo"),
            ("fr", "Pompe à cylindrée fixe"),
            ("ja", "固定変位ポンプ"),
            ("ko", "고정 배량 펌프"),
        ]),
    );
    translation_map.set_translation_key(
        "Floor",
        HashMap::from([
            ("en", "Floor"),
            ("zh", "向下取整"),
            ("de", "Abrunden"),
            ("es", "Piso"),
            ("fr", "Partie entière inférieure"),
            ("ja", "切り捨て"),
            ("ko", "내림"),
        ]),
    );
    translation_map.set_translation_key(
        "Flow sensor",
        HashMap::from([
            ("en", "Flow sensor"),
            ("zh", "流量传感器"),
            ("de", "Flusssensor"),
            ("es", "Sensor de caudal"),
            ("fr", "Capteur de débit"),
            ("ja", "流量センサー"),
            ("ko", "유량 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Flow source",
        HashMap::from([
            ("en", "Flow source"),
            ("zh", "流量源"),
            ("de", "Flussquelle"),
            ("es", "Fuente de caudal"),
            ("fr", "Source de débit"),
            ("ja", "流量源"),
            ("ko", "유량 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Force sensor",
        HashMap::from([
            ("en", "Force sensor"),
            ("zh", "力传感器"),
            ("de", "Kraftsensor"),
            ("es", "Sensor de fuerza"),
            ("fr", "Capteur de force"),
            ("ja", "力センサー"),
            ("ko", "힘 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Force source",
        HashMap::from([
            ("en", "Force source"),
            ("zh", "力源"),
            ("de", "Kraftquelle"),
            ("es", "Fuente de fuerza"),
            ("fr", "Source de force"),
            ("ja", "力源"),
            ("ko", "힘 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Fork node",
        HashMap::from([
            ("en", "Fork node"),
            ("zh", "分叉节点"),
            ("de", "Gabelungsknoten"),
            ("es", "Nodo de bifurcación"),
            ("fr", "Nœud de bifurcation"),
            ("ja", "フォークノード"),
            ("ko", "포크 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Free-length wall",
        HashMap::from([
            ("en", "Free-length wall"),
            ("zh", "自由长度墙"),
            ("de", "Wand mit freier Länge"),
            ("es", "Pared de longitud libre"),
            ("fr", "Paroi à longueur libre"),
            ("ja", "自由長ウォール"),
            ("ko", "자유 길이 벽"),
        ]),
    );
    translation_map.set_translation_key(
        "Gain",
        HashMap::from([
            ("en", "Gain"),
            ("zh", "增益"),
            ("de", "Verstärkung"),
            ("es", "Ganancia"),
            ("fr", "Gain"),
            ("ja", "ゲイン"),
            ("ko", "게인"),
        ]),
    );
    translation_map.set_translation_key(
        "Gear clutch",
        HashMap::from([
            ("en", "Gear clutch"),
            ("zh", "齿轮离合器"),
            ("de", "Zahnradkupplung"),
            ("es", "Embrague de engranaje"),
            ("fr", "Embrayage à engrenages"),
            ("ja", "ギアクラッチ"),
            ("ko", "기어 클러치"),
        ]),
    );
    translation_map.set_translation_key(
        "Gear shaft",
        HashMap::from([
            ("en", "Gear shaft"),
            ("zh", "齿轮轴"),
            ("de", "Getriebewelle"),
            ("es", "Eje de engranaje"),
            ("fr", "Arbre à engrenages"),
            ("ja", "ギアシャフト"),
            ("ko", "기어 축"),
        ]),
    );
    translation_map.set_translation_key(
        "Greater than",
        HashMap::from([
            ("en", "Greater than"),
            ("zh", "大于"),
            ("de", "Größer als"),
            ("es", "Mayor que"),
            ("fr", "Supérieur à"),
            ("ja", "より大きい"),
            ("ko", "보다 큼"),
        ]),
    );
    translation_map.set_translation_key(
        "Ground",
        HashMap::from([
            ("en", "Ground"),
            ("zh", "接地"),
            ("de", "Masse"),
            ("es", "Tierra"),
            ("fr", "Masse"),
            ("ja", "接地"),
            ("ko", "접지"),
        ]),
    );
    translation_map.set_translation_key(
        "Hose",
        HashMap::from([
            ("en", "Hose"),
            ("zh", "软管"),
            ("de", "Schlauch"),
            ("es", "Manguera"),
            ("fr", "Tuyau"),
            ("ja", "ホース"),
            ("ko", "호스"),
        ]),
    );
    translation_map.set_translation_key(
        "Hydraulic accumulator",
        HashMap::from([
            ("en", "Hydraulic accumulator"),
            ("zh", "液压蓄能器"),
            ("de", "Hydraulikspeicher"),
            ("es", "Acumulador hidráulico"),
            ("fr", "Accumulateur hydraulique"),
            ("ja", "油圧アキュムレータ"),
            ("ko", "유압 어큐뮬레이터"),
        ]),
    );
    translation_map.set_translation_key(
        "Hydraulic plug",
        HashMap::from([
            ("en", "Hydraulic plug"),
            ("zh", "液压堵头"),
            ("de", "Hydraulikstopfen"),
            ("es", "Tapón hidráulico"),
            ("fr", "Bouchon hydraulique"),
            ("ja", "油圧プラグ"),
            ("ko", "유압 플러그"),
        ]),
    );
    translation_map.set_translation_key(
        "Hydraulic power sensor",
        HashMap::from([
            ("en", "Hydraulic power sensor"),
            ("zh", "液压功率传感器"),
            ("de", "Hydraulikleistungssensor"),
            ("es", "Sensor de potencia hidráulica"),
            ("fr", "Capteur de puissance hydraulique"),
            ("ja", "油圧動力センサー"),
            ("ko", "유압 동력 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Hyperbolic cosine",
        HashMap::from([
            ("en", "Hyperbolic cosine"),
            ("zh", "双曲余弦"),
            ("de", "Kosinus hyperbolicus"),
            ("es", "Coseno hiperbólico"),
            ("fr", "Cosinus hyperbolique"),
            ("ja", "双曲線余弦"),
            ("ko", "쌍곡선 코사인"),
        ]),
    );
    translation_map.set_translation_key(
        "Hyperbolic sine",
        HashMap::from([
            ("en", "Hyperbolic sine"),
            ("zh", "双曲正弦"),
            ("de", "Sinus hyperbolicus"),
            ("es", "Seno hiperbólico"),
            ("fr", "Sinus hyperbolique"),
            ("ja", "双曲線正弦"),
            ("ko", "쌍곡선 사인"),
        ]),
    );
    translation_map.set_translation_key(
        "Hyperbolic tangent",
        HashMap::from([
            ("en", "Hyperbolic tangent"),
            ("zh", "双曲正切"),
            ("de", "Tangens hyperbolicus"),
            ("es", "Tangente hiperbólica"),
            ("fr", "Tangente hyperbolique"),
            ("ja", "双曲線正接"),
            ("ko", "쌍곡선 탄젠트"),
        ]),
    );
    translation_map.set_translation_key(
        "Hysteresis",
        HashMap::from([
            ("en", "Hysteresis"),
            ("zh", "滞环"),
            ("de", "Hysterese"),
            ("es", "Histéresis"),
            ("fr", "Hystérésis"),
            ("ja", "ヒステリシス"),
            ("ko", "히스테리시스"),
        ]),
    );
    translation_map.set_translation_key(
        "Inductance",
        HashMap::from([
            ("en", "Inductance"),
            ("zh", "电感"),
            ("de", "Induktivität"),
            ("es", "Inductancia"),
            ("fr", "Inductance"),
            ("ja", "インダクタンス"),
            ("ko", "인덕턴스"),
        ]),
    );
    translation_map.set_translation_key(
        "Initial node",
        HashMap::from([
            ("en", "Initial node"),
            ("zh", "初始节点"),
            ("de", "Startknoten"),
            ("es", "Nodo inicial"),
            ("fr", "Nœud initial"),
            ("ja", "初期ノード"),
            ("ko", "초기 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Integrator",
        HashMap::from([
            ("en", "Integrator"),
            ("zh", "积分器"),
            ("de", "Integrator"),
            ("es", "Integrador"),
            ("fr", "Intégrateur"),
            ("ja", "積分器"),
            ("ko", "적분기"),
        ]),
    );
    translation_map.set_translation_key(
        "JK latch",
        HashMap::from([
            ("en", "JK latch"),
            ("zh", "JK锁存器"),
            ("de", "JK-Latch"),
            ("es", "Biestable JK"),
            ("fr", "Bascule JK"),
            ("ja", "JKラッチ"),
            ("ko", "JK 래치"),
        ]),
    );
    translation_map.set_translation_key(
        "Join node",
        HashMap::from([
            ("en", "Join node"),
            ("zh", "汇合节点"),
            ("de", "Synchronisationsknoten"),
            ("es", "Nodo de unión"),
            ("fr", "Nœud de synchronisation"),
            ("ja", "ジョインノード"),
            ("ko", "조인 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Laminar orifice",
        HashMap::from([
            ("en", "Laminar orifice"),
            ("zh", "层流孔口"),
            ("de", "Laminarblende"),
            ("es", "Orificio laminar"),
            ("fr", "Orifice laminaire"),
            ("ja", "層流オリフィス"),
            ("ko", "층류 오리피스"),
        ]),
    );
    translation_map.set_translation_key(
        "Linear spring",
        HashMap::from([
            ("en", "Linear spring"),
            ("zh", "线性弹簧"),
            ("de", "Lineare Feder"),
            ("es", "Resorte lineal"),
            ("fr", "Ressort linéaire"),
            ("ja", "線形ばね"),
            ("ko", "선형 스프링"),
        ]),
    );
    translation_map.set_translation_key(
        "Lossless T-connector",
        HashMap::from([
            ("en", "Lossless T-connector"),
            ("zh", "无损T型接头"),
            ("de", "Verlustfreies T-Stück"),
            ("es", "Conector en T sin pérdidas"),
            ("fr", "Raccord en T sans perte"),
            ("ja", "無損失T字コネクタ"),
            ("ko", "무손실 T형 커넥터"),
        ]),
    );
    translation_map.set_translation_key(
        "Lossless connector",
        HashMap::from([
            ("en", "Lossless connector"),
            ("zh", "无损连接器"),
            ("de", "Verlustfreier Verbinder"),
            ("es", "Conector sin pérdidas"),
            ("fr", "Connecteur sans pertes"),
            ("ja", "損失なしコネクタ"),
            ("ko", "무손실 커넥터"),
        ]),
    );
    translation_map.set_translation_key(
        "Mass",
        HashMap::from([
            ("en", "Mass"),
            ("zh", "质量"),
            ("de", "Masse"),
            ("es", "Masa"),
            ("fr", "Masse"),
            ("ja", "質量"),
            ("ko", "질량"),
        ]),
    );
    translation_map.set_translation_key(
        "Mass flow sensor",
        HashMap::from([
            ("en", "Mass flow sensor"),
            ("zh", "质量流量传感器"),
            ("de", "Massenstromsensor"),
            ("es", "Sensor de flujo másico"),
            ("fr", "Capteur de débit massique"),
            ("ja", "質量流量センサー"),
            ("ko", "질량 유량 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Mass flow source",
        HashMap::from([
            ("en", "Mass flow source"),
            ("zh", "质量流量源"),
            ("de", "Massenstromquelle"),
            ("es", "Fuente de flujo másico"),
            ("fr", "Source de débit massique"),
            ("ja", "質量流量源"),
            ("ko", "질량 유량 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Mass with Coulomb friction",
        HashMap::from([
            ("en", "Mass with Coulomb friction"),
            ("zh", "带库仑摩擦的质量块"),
            ("de", "Masse mit Coulomb-Reibung"),
            ("es", "Masa con fricción de Coulomb"),
            ("fr", "Masse avec frottement de Coulomb"),
            ("ja", "クーロン摩擦付き質量"),
            ("ko", "쿨롱 마찰 질량"),
        ]),
    );
    translation_map.set_translation_key(
        "Mass with lever",
        HashMap::from([
            ("en", "Mass with lever"),
            ("zh", "带杠杆的质量块"),
            ("de", "Masse mit Hebel"),
            ("es", "Masa con palanca"),
            ("fr", "Masse avec levier"),
            ("ja", "レバー付き質量"),
            ("ko", "레버 부착 질량"),
        ]),
    );
    translation_map.set_translation_key(
        "Maximum",
        HashMap::from([
            ("en", "Maximum"),
            ("zh", "最大值"),
            ("de", "Maximum"),
            ("es", "Máximo"),
            ("fr", "Maximum"),
            ("ja", "最大値"),
            ("ko", "최대값"),
        ]),
    );
    translation_map.set_translation_key(
        "Merge node",
        HashMap::from([
            ("en", "Merge node"),
            ("zh", "合并节点"),
            ("de", "Zusammenführungsknoten"),
            ("es", "Nodo de fusión"),
            ("fr", "Nœud de fusion"),
            ("ja", "マージノード"),
            ("ko", "병합 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Minimum",
        HashMap::from([
            ("en", "Minimum"),
            ("zh", "最小值"),
            ("de", "Minimum"),
            ("es", "Mínimo"),
            ("fr", "Minimum"),
            ("ja", "最小値"),
            ("ko", "최소값"),
        ]),
    );
    translation_map.set_translation_key(
        "Motor",
        HashMap::from([
            ("en", "Motor"),
            ("zh", "电机"),
            ("de", "Motor"),
            ("es", "Motor"),
            ("fr", "Moteur"),
            ("ja", "モータ"),
            ("ko", "모터"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port action state",
        HashMap::from([
            ("en", "Multi-port action state"),
            ("zh", "多端口动作状态"),
            ("de", "Mehrport-Aktionszustand"),
            ("es", "Estado de acción multipuerto"),
            ("fr", "État d'action multiport"),
            ("ja", "マルチポートアクション状態"),
            ("ko", "다중 포트 동작 상태"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port capacitance",
        HashMap::from([
            ("en", "Multi-port capacitance"),
            ("zh", "多端口电容"),
            ("de", "Mehrport-Kapazität"),
            ("es", "Capacitancia multipuerto"),
            ("fr", "Capacité multiport"),
            ("ja", "マルチポートキャパシタンス"),
            ("ko", "다중 포트 정전용량"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port fixed support",
        HashMap::from([
            ("en", "Multi-port fixed support"),
            ("zh", "多端口固定支座"),
            ("de", "Mehrport-Festlager"),
            ("es", "Soporte fijo multipuerto"),
            ("fr", "Support fixe multiport"),
            ("ja", "マルチポート固定支持"),
            ("ko", "다중 포트 고정 지지대"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port fork node",
        HashMap::from([
            ("en", "Multi-port fork node"),
            ("zh", "多端口分叉节点"),
            ("de", "Mehrport-Gabelungsknoten"),
            ("es", "Nodo de bifurcación multipuerto"),
            ("fr", "Nœud de bifurcation multiport"),
            ("ja", "マルチポートフォークノード"),
            ("ko", "다중 포트 포크 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port hydraulic volume",
        HashMap::from([
            ("en", "Multi-port hydraulic volume"),
            ("zh", "多端口液压容腔"),
            ("de", "Mehrport-Hydraulikvolumen"),
            ("es", "Volumen hidráulico multipuerto"),
            ("fr", "Volume hydraulique multiport"),
            ("ja", "マルチポート油圧容積"),
            ("ko", "다중 포트 유압 체적"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port join node",
        HashMap::from([
            ("en", "Multi-port join node"),
            ("zh", "多端口汇合节点"),
            ("de", "Mehrport-Synchronisationsknoten"),
            ("es", "Nodo de unión multipuerto"),
            ("fr", "Nœud de synchronisation multiport"),
            ("ja", "マルチポートジョインノード"),
            ("ko", "다중 포트 조인 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port mass",
        HashMap::from([
            ("en", "Multi-port mass"),
            ("zh", "多端口质量块"),
            ("de", "Mehrport-Masse"),
            ("es", "Masa multipuerto"),
            ("fr", "Masse multiport"),
            ("ja", "マルチポート質量"),
            ("ko", "다중 포트 질량"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port merge node",
        HashMap::from([
            ("en", "Multi-port merge node"),
            ("zh", "多端口合并节点"),
            ("de", "Mehrport-Zusammenführungsknoten"),
            ("es", "Nodo de fusión multipuerto"),
            ("fr", "Nœud de fusion multiport"),
            ("ja", "マルチポートマージノード"),
            ("ko", "다중 포트 병합 노드"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port rotational inertia",
        HashMap::from([
            ("en", "Multi-port rotational inertia"),
            ("zh", "多端口转动惯量"),
            ("de", "Mehrport-Drehträgheit"),
            ("es", "Inercia rotacional multipuerto"),
            ("fr", "Inertie rotative multiport"),
            ("ja", "マルチポート回転慣性"),
            ("ko", "다중 포트 회전 관성"),
        ]),
    );
    translation_map.set_translation_key(
        "Multi-port voltage source",
        HashMap::from([
            ("en", "Multi-port voltage source"),
            ("zh", "多端口电压源"),
            ("de", "Mehrport-Spannungsquelle"),
            ("es", "Fuente de tensión multipuerto"),
            ("fr", "Source de tension multiport"),
            ("ja", "マルチポート電圧源"),
            ("ko", "다중 포트 전압원"),
        ]),
    );
    translation_map.set_translation_key(
        "Multiply",
        HashMap::from([
            ("en", "Multiply"),
            ("zh", "乘法"),
            ("de", "Multiplikation"),
            ("es", "Multiplicación"),
            ("fr", "Multiplication"),
            ("ja", "乗算"),
            ("ko", "곱셈"),
        ]),
    );
    translation_map.set_translation_key(
        "Natural logarithm",
        HashMap::from([
            ("en", "Natural logarithm"),
            ("zh", "自然对数"),
            ("de", "Natürlicher Logarithmus"),
            ("es", "Logaritmo natural"),
            ("fr", "Logarithme naturel"),
            ("ja", "自然対数"),
            ("ko", "자연로그"),
        ]),
    );
    translation_map.set_translation_key(
        "Noise generator",
        HashMap::from([
            ("en", "Noise generator"),
            ("zh", "噪声发生器"),
            ("de", "Rauschgenerator"),
            ("es", "Generador de ruido"),
            ("fr", "Générateur de bruit"),
            ("ja", "ノイズ発生器"),
            ("ko", "잡음 발생기"),
        ]),
    );
    translation_map.set_translation_key(
        "Not",
        HashMap::from([
            ("en", "Not"),
            ("zh", "非"),
            ("de", "Nicht"),
            ("es", "NO"),
            ("fr", "Non"),
            ("ja", "NOT"),
            ("ko", "NOT"),
        ]),
    );
    translation_map.set_translation_key(
        "Open-center valve",
        HashMap::from([
            ("en", "Open-center valve"),
            ("zh", "中开式换向阀"),
            ("de", "Open-Center-Ventil"),
            ("es", "Válvula de centro abierto"),
            ("fr", "Distributeur à centre ouvert"),
            ("ja", "オープンセンタ弁"),
            ("ko", "오픈 센터 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Or",
        HashMap::from([
            ("en", "Or"),
            ("zh", "或"),
            ("de", "Oder"),
            ("es", "O"),
            ("fr", "Ou"),
            ("ja", "OR"),
            ("ko", "OR"),
        ]),
    );
    translation_map.set_translation_key(
        "Over-center valve",
        HashMap::from([
            ("en", "Over-center valve"),
            ("zh", "平衡阀"),
            ("de", "Senkbremsventil"),
            ("es", "Válvula de contrabalance"),
            ("fr", "Valve d'équilibrage"),
            ("ja", "カウンタバランス弁"),
            ("ko", "오버센터 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "PI-lead controller",
        HashMap::from([
            ("en", "PI-lead controller"),
            ("zh", "PI超前控制器"),
            ("de", "PI-Lead-Regler"),
            ("es", "Controlador PI de adelanto"),
            ("fr", "Régulateur PI à avance de phase"),
            ("ja", "PIリード制御器"),
            ("ko", "PI 리드 제어기"),
        ]),
    );
    translation_map.set_translation_key(
        "PID controller",
        HashMap::from([
            ("en", "PID controller"),
            ("zh", "PID控制器"),
            ("de", "PID-Regler"),
            ("es", "Controlador PID"),
            ("fr", "Régulateur PID"),
            ("ja", "PID控制器"),
            ("ko", "PID 제어기"),
        ]),
    );
    translation_map.set_translation_key(
        "PWM DC converter",
        HashMap::from([
            ("en", "PWM DC converter"),
            ("zh", "PWM直流变换器"),
            ("de", "PWM-Gleichspannungswandler"),
            ("es", "Convertidor CC PWM"),
            ("fr", "Convertisseur CC MLI"),
            ("ja", "PWM直流コンバータ"),
            ("ko", "PWM 직류 변환기"),
        ]),
    );
    translation_map.set_translation_key(
        "Petri-net connector",
        HashMap::from([
            ("en", "Petri-net connector"),
            ("zh", "Petri网连接器"),
            ("de", "Petrinetz-Verbinder"),
            ("es", "Conector de red de Petri"),
            ("fr", "Connecteur de réseau de Petri"),
            ("ja", "ペトリネットコネクタ"),
            ("ko", "페트리 넷 커넥터"),
        ]),
    );
    translation_map.set_translation_key(
        "Pilot-controlled check valve",
        HashMap::from([
            ("en", "Pilot-controlled check valve"),
            ("zh", "液控单向阀"),
            ("de", "Entsperrbares Rückschlagventil"),
            ("es", "Válvula antirretorno pilotada"),
            ("fr", "Clapet anti-retour piloté"),
            ("ja", "パイロット操作逆止弁"),
            ("ko", "파일럿 제어 체크 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Piston accumulator",
        HashMap::from([
            ("en", "Piston accumulator"),
            ("zh", "活塞式蓄能器"),
            ("de", "Kolbenspeicher"),
            ("es", "Acumulador de pistón"),
            ("fr", "Accumulateur à piston"),
            ("ja", "ピストンアキュムレータ"),
            ("ko", "피스톤 어큐뮬레이터"),
        ]),
    );
    translation_map.set_translation_key(
        "Pneumatic machine",
        HashMap::from([
            ("en", "Pneumatic machine"),
            ("zh", "气动机械"),
            ("de", "Pneumatische Maschine"),
            ("es", "Máquina neumática"),
            ("fr", "Machine pneumatique"),
            ("ja", "空気圧機械"),
            ("ko", "공기압 기계"),
        ]),
    );
    translation_map.set_translation_key(
        "Pneumatic orifice",
        HashMap::from([
            ("en", "Pneumatic orifice"),
            ("zh", "气动孔口"),
            ("de", "Pneumatische Blende"),
            ("es", "Orificio neumático"),
            ("fr", "Orifice pneumatique"),
            ("ja", "空気圧オリフィス"),
            ("ko", "공기압 오리피스"),
        ]),
    );
    translation_map.set_translation_key(
        "Position sensor",
        HashMap::from([
            ("en", "Position sensor"),
            ("zh", "位置传感器"),
            ("de", "Positionssensor"),
            ("es", "Sensor de posición"),
            ("fr", "Capteur de position"),
            ("ja", "位置センサー"),
            ("ko", "위치 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Power",
        HashMap::from([
            ("en", "Power"),
            ("zh", "幂运算"),
            ("de", "Potenz"),
            ("es", "Potencia"),
            ("fr", "Puissance"),
            ("ja", "べき乗"),
            ("ko", "거듭제곱"),
        ]),
    );
    translation_map.set_translation_key(
        "Pre-loaded check valve",
        HashMap::from([
            ("en", "Pre-loaded check valve"),
            ("zh", "预载单向阀"),
            ("de", "Vorgespanntes Rückschlagventil"),
            ("es", "Válvula antirretorno precargada"),
            ("fr", "Clapet anti-retour taré"),
            ("ja", "ばね付き逆止弁"),
            ("ko", "예압 체크 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure compensating valve",
        HashMap::from([
            ("en", "Pressure compensating valve"),
            ("zh", "压力补偿阀"),
            ("de", "Druckwaage"),
            ("es", "Válvula compensadora de presión"),
            ("fr", "Balance de pression"),
            ("ja", "圧力補償弁"),
            ("ko", "압력 보상 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure reducing valve",
        HashMap::from([
            ("en", "Pressure reducing valve"),
            ("zh", "减压阀"),
            ("de", "Druckminderventil"),
            ("es", "Válvula reductora de presión"),
            ("fr", "Réducteur de pression"),
            ("ja", "減圧弁"),
            ("ko", "감압 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure relief valve",
        HashMap::from([
            ("en", "Pressure relief valve"),
            ("zh", "溢流阀"),
            ("de", "Druckbegrenzungsventil"),
            ("es", "Válvula limitadora de presión"),
            ("fr", "Limiteur de pression"),
            ("ja", "リリーフ弁"),
            ("ko", "압력 릴리프 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure sensor",
        HashMap::from([
            ("en", "Pressure sensor"),
            ("zh", "压力传感器"),
            ("de", "Drucksensor"),
            ("es", "Sensor de presión"),
            ("fr", "Capteur de pression"),
            ("ja", "圧力センサー"),
            ("ko", "압력 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure source",
        HashMap::from([
            ("en", "Pressure source"),
            ("zh", "压力源"),
            ("de", "Druckquelle"),
            ("es", "Fuente de presión"),
            ("fr", "Source de pression"),
            ("ja", "圧力源"),
            ("ko", "압력 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure-controlled pump",
        HashMap::from([
            ("en", "Pressure-controlled pump"),
            ("zh", "恒压变量泵"),
            ("de", "Druckgeregelte Pumpe"),
            ("es", "Bomba controlada por presión"),
            ("fr", "Pompe régulée en pression"),
            ("ja", "圧力制御ポンプ"),
            ("ko", "압력 제어 펌프"),
        ]),
    );
    translation_map.set_translation_key(
        "Pressure-temperature source",
        HashMap::from([
            ("en", "Pressure-temperature source"),
            ("zh", "压力温度源"),
            ("de", "Druck-Temperatur-Quelle"),
            ("es", "Fuente de presión-temperatura"),
            ("fr", "Source pression-température"),
            ("ja", "圧力・温度源"),
            ("ko", "압력·온도 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Pulley",
        HashMap::from([
            ("en", "Pulley"),
            ("zh", "滑轮"),
            ("de", "Umlenkrolle"),
            ("es", "Polea"),
            ("fr", "Poulie"),
            ("ja", "プーリー"),
            ("ko", "풀리"),
        ]),
    );
    translation_map.set_translation_key(
        "Pulse",
        HashMap::from([
            ("en", "Pulse"),
            ("zh", "脉冲"),
            ("de", "Puls"),
            ("es", "Pulso"),
            ("fr", "Impulsion"),
            ("ja", "パルス"),
            ("ko", "펄스"),
        ]),
    );
    translation_map.set_translation_key(
        "Pulse wave",
        HashMap::from([
            ("en", "Pulse wave"),
            ("zh", "脉冲波"),
            ("de", "Pulswelle"),
            ("es", "Onda de pulsos"),
            ("fr", "Onde impulsionnelle"),
            ("ja", "パルス波"),
            ("ko", "펄스파"),
        ]),
    );
    translation_map.set_translation_key(
        "Quad route",
        HashMap::from([
            ("en", "Quad route"),
            ("zh", "四路路由"),
            ("de", "Vierfach-Verteiler"),
            ("es", "Ruta cuádruple"),
            ("fr", "Routage quadruple"),
            ("ja", "4系統ルート"),
            ("ko", "사중 라우트"),
        ]),
    );
    translation_map.set_translation_key(
        "Rack and pinion",
        HashMap::from([
            ("en", "Rack and pinion"),
            ("zh", "齿轮齿条"),
            ("de", "Zahnstange und Ritzel"),
            ("es", "Cremallera y piñón"),
            ("fr", "Crémaillère et pignon"),
            ("ja", "ラックピニオン"),
            ("ko", "랙 앤 피니언"),
        ]),
    );
    translation_map.set_translation_key(
        "Ramp",
        HashMap::from([
            ("en", "Ramp"),
            ("zh", "斜坡"),
            ("de", "Rampe"),
            ("es", "Rampa"),
            ("fr", "Rampe"),
            ("ja", "ランプ"),
            ("ko", "램프"),
        ]),
    );
    translation_map.set_translation_key(
        "Rate limiter",
        HashMap::from([
            ("en", "Rate limiter"),
            ("zh", "速率限制器"),
            ("de", "Begrenzer"),
            ("es", "Limitador de velocidad"),
            ("fr", "Limiteur de pente"),
            ("ja", "レートリミッタ"),
            ("ko", "레이트 리미터"),
        ]),
    );
    translation_map.set_translation_key(
        "Resistor",
        HashMap::from([
            ("en", "Resistor"),
            ("zh", "电阻"),
            ("de", "Widerstand"),
            ("es", "Resistencia"),
            ("fr", "Résistance"),
            ("ja", "抵抗"),
            ("ko", "저항"),
        ]),
    );
    translation_map.set_translation_key(
        "Rotational inertia",
        HashMap::from([
            ("en", "Rotational inertia"),
            ("zh", "转动惯量"),
            ("de", "Massenträgheit"),
            ("es", "Inercia rotacional"),
            ("fr", "Inertie rotative"),
            ("ja", "回転慣性"),
            ("ko", "관성 모멘트"),
        ]),
    );
    translation_map.set_translation_key(
        "Rotational inertia with Coulomb friction",
        HashMap::from([
            ("en", "Rotational inertia with Coulomb friction"),
            ("zh", "带库仑摩擦的转动惯量"),
            ("de", "Drehträgheit mit Coulomb-Reibung"),
            ("es", "Inercia rotacional con fricción de Coulomb"),
            ("fr", "Inertie rotative avec frottement de Coulomb"),
            ("ja", "クーロン摩擦付き回転慣性"),
            ("ko", "쿨롱 마찰 회전 관성"),
        ]),
    );
    translation_map.set_translation_key(
        "Rotational inertia with gear ratio",
        HashMap::from([
            ("en", "Rotational inertia with gear ratio"),
            ("zh", "带传动比的转动惯量"),
            ("de", "Drehträgheit mit Übersetzungsverhältnis"),
            ("es", "Inercia rotacional con relación de transmisión"),
            ("fr", "Inertie rotative avec rapport d'engrenage"),
            ("ja", "ギア比付き回転慣性"),
            ("ko", "기어비 부착 회전 관성"),
        ]),
    );
    translation_map.set_translation_key(
        "Rotational shaft",
        HashMap::from([
            ("en", "Rotational shaft"),
            ("zh", "旋转轴"),
            ("de", "Drehwelle"),
            ("es", "Eje de rotación"),
            ("fr", "Arbre de rotation"),
            ("ja", "回転軸"),
            ("ko", "회전 축"),
        ]),
    );
    translation_map.set_translation_key(
        "Round",
        HashMap::from([
            ("en", "Round"),
            ("zh", "四舍五入"),
            ("de", "Runden"),
            ("es", "Redondeo"),
            ("fr", "Arrondi"),
            ("ja", "四捨五入"),
            ("ko", "반올림"),
        ]),
    );
    translation_map.set_translation_key(
        "SR latch",
        HashMap::from([
            ("en", "SR latch"),
            ("zh", "SR锁存器"),
            ("de", "SR-Latch"),
            ("es", "Biestable SR"),
            ("fr", "Bascule SR"),
            ("ja", "SRラッチ"),
            ("ko", "SR 래치"),
        ]),
    );
    translation_map.set_translation_key(
        "Sample and hold",
        HashMap::from([
            ("en", "Sample and hold"),
            ("zh", "采样保持"),
            ("de", "Abtast-Halte-Glied"),
            ("es", "Muestreo y retención"),
            ("fr", "Échantillonneur-bloqueur"),
            ("ja", "サンプルホールド"),
            ("ko", "샘플 앤 홀드"),
        ]),
    );
    translation_map.set_translation_key(
        "Saturation",
        HashMap::from([
            ("en", "Saturation"),
            ("zh", "饱和"),
            ("de", "Sättigung"),
            ("es", "Saturación"),
            ("fr", "Saturation"),
            ("ja", "飽和"),
            ("ko", "포화"),
        ]),
    );
    translation_map.set_translation_key(
        "Second-order high-pass filter",
        HashMap::from([
            ("en", "Second-order high-pass filter"),
            ("zh", "二阶高通滤波器"),
            ("de", "Hochpassfilter zweiter Ordnung"),
            ("es", "Filtro paso alto de segundo orden"),
            ("fr", "Filtre passe-haut du second ordre"),
            ("ja", "2次ハイパスフィルタ"),
            ("ko", "2차 고역 통과 필터"),
        ]),
    );
    translation_map.set_translation_key(
        "Second-order low-pass filter",
        HashMap::from([
            ("en", "Second-order low-pass filter"),
            ("zh", "二阶低通滤波器"),
            ("de", "Tiefpassfilter zweiter Ordnung"),
            ("es", "Filtro paso bajo de segundo orden"),
            ("fr", "Filtre passe-bas du second ordre"),
            ("ja", "2次ローパスフィルタ"),
            ("ko", "2차 저역 통과 필터"),
        ]),
    );
    translation_map.set_translation_key(
        "Second-order transfer function",
        HashMap::from([
            ("en", "Second-order transfer function"),
            ("zh", "二阶传递函数"),
            ("de", "Transferfunktion zweiter Ordnung"),
            ("es", "Función de transferencia de segundo orden"),
            ("fr", "Fonction de transfert du second ordre"),
            ("ja", "二次伝達関数"),
            ("ko", "2차 전달함수"),
        ]),
    );
    translation_map.set_translation_key(
        "Shuttle valve",
        HashMap::from([
            ("en", "Shuttle valve"),
            ("zh", "梭阀"),
            ("de", "Wechselventil"),
            ("es", "Válvula selectora"),
            ("fr", "Sélecteur de circuit"),
            ("ja", "シャトル弁"),
            ("ko", "셔틀 밸브"),
        ]),
    );
    translation_map.set_translation_key(
        "Sign",
        HashMap::from([
            ("en", "Sign"),
            ("zh", "符号"),
            ("de", "Vorzeichen"),
            ("es", "Signo"),
            ("fr", "Signe"),
            ("ja", "符号"),
            ("ko", "부호"),
        ]),
    );
    translation_map.set_translation_key(
        "Signal logger",
        HashMap::from([
            ("en", "Signal logger"),
            ("zh", "信号记录器"),
            ("de", "Signal-Logger"),
            ("es", "Registrador de señales"),
            ("fr", "Enregistreur de signaux"),
            ("ja", "信号ロガー"),
            ("ko", "신호 로거"),
        ]),
    );
    translation_map.set_translation_key(
        "Signal sink",
        HashMap::from([
            ("en", "Signal sink"),
            ("zh", "信号槽"),
            ("de", "Signal Senke"),
            ("es", "Sumidero de señal"),
            ("fr", "Puits de signal"),
            ("ja", "シンク"),
            ("ko", "싱크"),
        ]),
    );
    translation_map.set_translation_key(
        "Sine",
        HashMap::from([
            ("en", "Sine"),
            ("zh", "正弦"),
            ("de", "Sinus"),
            ("es", "Seno"),
            ("fr", "Sinus"),
            ("ja", "正弦"),
            ("ko", "사인"),
        ]),
    );
    translation_map.set_translation_key(
        "Sine wave",
        HashMap::from([
            ("en", "Sine wave"),
            ("zh", "正弦波"),
            ("de", "Sinuswelle"),
            ("es", "Onda sinusoidal"),
            ("fr", "Onde sinusoïdale"),
            ("ja", "正弦波"),
            ("ko", "정현파"),
        ]),
    );
    translation_map.set_translation_key(
        "Smaller than",
        HashMap::from([
            ("en", "Smaller than"),
            ("zh", "小于"),
            ("de", "Kleiner als"),
            ("es", "Menor que"),
            ("fr", "Inférieur à"),
            ("ja", "より小さい"),
            ("ko", "보다 작음"),
        ]),
    );
    translation_map.set_translation_key(
        "Soft step",
        HashMap::from([
            ("en", "Soft step"),
            ("zh", "平滑阶跃"),
            ("de", "Sanfter Sprung"),
            ("es", "Escalón suave"),
            ("fr", "Échelon lissé"),
            ("ja", "ソフトステップ"),
            ("ko", "소프트 스텝"),
        ]),
    );
    translation_map.set_translation_key(
        "Speed sensor",
        HashMap::from([
            ("en", "Speed sensor"),
            ("zh", "速度传感器"),
            ("de", "Geschwindigkeitssensor"),
            ("es", "Sensor de velocidad"),
            ("fr", "Capteur de vitesse"),
            ("ja", "速度センサー"),
            ("ko", "속도 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Spring with slack",
        HashMap::from([
            ("en", "Spring with slack"),
            ("zh", "带间隙弹簧"),
            ("de", "Feder mit Spiel"),
            ("es", "Resorte con holgura"),
            ("fr", "Ressort avec jeu"),
            ("ja", "遊びばね"),
            ("ko", "슬랙 스프링"),
        ]),
    );
    translation_map.set_translation_key(
        "Square",
        HashMap::from([
            ("en", "Square"),
            ("zh", "平方"),
            ("de", "Quadrat"),
            ("es", "Cuadrado"),
            ("fr", "Carré"),
            ("ja", "二乗"),
            ("ko", "제곱"),
        ]),
    );
    translation_map.set_translation_key(
        "Square root",
        HashMap::from([
            ("en", "Square root"),
            ("zh", "平方根"),
            ("de", "Quadratwurzel"),
            ("es", "Raíz cuadrada"),
            ("fr", "Racine carrée"),
            ("ja", "平方根"),
            ("ko", "제곱근"),
        ]),
    );
    translation_map.set_translation_key(
        "Square wave",
        HashMap::from([
            ("en", "Square wave"),
            ("zh", "方波"),
            ("de", "Rechteckwelle"),
            ("es", "Onda cuadrada"),
            ("fr", "Onde carrée"),
            ("ja", "矩形波"),
            ("ko", "사각파"),
        ]),
    );
    translation_map.set_translation_key(
        "Staircase",
        HashMap::from([
            ("en", "Staircase"),
            ("zh", "阶梯波"),
            ("de", "Treppenfunktion"),
            ("es", "Escalera"),
            ("fr", "Signal en escalier"),
            ("ja", "階段波"),
            ("ko", "계단파"),
        ]),
    );
    translation_map.set_translation_key(
        "Steady-state identifier",
        HashMap::from([
            ("en", "Steady-state identifier"),
            ("zh", "稳态辨识器"),
            ("de", "Stationärzustands-Identifikator"),
            ("es", "Identificador de estado estacionario"),
            ("fr", "Identificateur d'état permanent"),
            ("ja", "定常状態識別子"),
            ("ko", "정상 상태 식별자"),
        ]),
    );
    translation_map.set_translation_key(
        "Step",
        HashMap::from([
            ("en", "Step"),
            ("zh", "阶跃"),
            ("de", "Stufe"),
            ("es", "Escalón"),
            ("fr", "Marche"),
            ("ja", "ステップ"),
            ("ko", "계단"),
        ]),
    );
    translation_map.set_translation_key(
        "Step with exponential delay",
        HashMap::from([
            ("en", "Step with exponential delay"),
            ("zh", "指数延迟阶跃"),
            ("de", "Sprung mit exponentieller Verzögerung"),
            ("es", "Escalón con retardo exponencial"),
            ("fr", "Échelon avec retard exponentiel"),
            ("ja", "指数遅延ステップ"),
            ("ko", "지수 지연 계단"),
        ]),
    );
    translation_map.set_translation_key(
        "Stop simulation",
        HashMap::from([
            ("en", "Stop simulation"),
            ("zh", "停止仿真"),
            ("de", "Simulation beenden"),
            ("es", "Detener simulación"),
            ("fr", "Arrêter la simulation"),
            ("ja", "シミュレーション停止"),
            ("ko", "시뮬레이션 중지"),
        ]),
    );
    translation_map.set_translation_key(
        "Subtract",
        HashMap::from([
            ("en", "Subtract"),
            ("zh", "减法"),
            ("de", "Subtraktion"),
            ("es", "Sustracción"),
            ("fr", "Soustraction"),
            ("ja", "減算"),
            ("ko", "뺄셈"),
        ]),
    );
    translation_map.set_translation_key(
        "Sum",
        HashMap::from([
            ("en", "Sum"),
            ("zh", "求和"),
            ("de", "Summe"),
            ("es", "Suma"),
            ("fr", "Somme"),
            ("ja", "合計"),
            ("ko", "합"),
        ]),
    );
    translation_map.set_translation_key(
        "Switch",
        HashMap::from([
            ("en", "Switch"),
            ("zh", "开关"),
            ("de", "Schalter"),
            ("es", "Interruptor"),
            ("fr", "Interrupteur"),
            ("ja", "スイッチ"),
            ("ko", "스위치"),
        ]),
    );
    translation_map.set_translation_key(
        "Symmetric cylinder",
        HashMap::from([
            ("en", "Symmetric cylinder"),
            ("zh", "对称液压缸"),
            ("de", "Gleichgangzylinder"),
            ("es", "Cilindro simétrico"),
            ("fr", "Vérin symétrique"),
            ("ja", "対称シリンダ"),
            ("ko", "대칭 실린더"),
        ]),
    );
    translation_map.set_translation_key(
        "Tangent",
        HashMap::from([
            ("en", "Tangent"),
            ("zh", "正切"),
            ("de", "Tangens"),
            ("es", "Tangente"),
            ("fr", "Tangente"),
            ("ja", "正接"),
            ("ko", "탄젠트"),
        ]),
    );
    translation_map.set_translation_key(
        "Tank",
        HashMap::from([
            ("en", "Tank"),
            ("zh", "油箱"),
            ("de", "Ölbehälter"),
            ("es", "Depósito"),
            ("fr", "Réservoir"),
            ("ja", "タンク"),
            ("ko", "탱크"),
        ]),
    );
    translation_map.set_translation_key(
        "Temperature sensor",
        HashMap::from([
            ("en", "Temperature sensor"),
            ("zh", "温度传感器"),
            ("de", "Temperatursensor"),
            ("es", "Sensor de temperatura"),
            ("fr", "Capteur de température"),
            ("ja", "温度センサー"),
            ("ko", "온도 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Time",
        HashMap::from([
            ("en", "Time"),
            ("zh", "时间"),
            ("de", "Zeit"),
            ("es", "Tiempo"),
            ("fr", "Temps"),
            ("ja", "時間"),
            ("ko", "시간"),
        ]),
    );
    translation_map.set_translation_key(
        "Time delay",
        HashMap::from([
            ("en", "Time delay"),
            ("zh", "时间延迟"),
            ("de", "Totzeit"),
            ("es", "Retardo de tiempo"),
            ("fr", "Retard temporel"),
            ("ja", "時間遅延"),
            ("ko", "시간 지연"),
        ]),
    );
    translation_map.set_translation_key(
        "Time step",
        HashMap::from([
            ("en", "Time step"),
            ("zh", "时间步长"),
            ("de", "Zeitschritt"),
            ("es", "Paso de tiempo"),
            ("fr", "Pas de temps"),
            ("ja", "時間刻み"),
            ("ko", "시간 간격"),
        ]),
    );
    translation_map.set_translation_key(
        "Torque sensor",
        HashMap::from([
            ("en", "Torque sensor"),
            ("zh", "扭矩传感器"),
            ("de", "Drehmomentsensor"),
            ("es", "Sensor de par"),
            ("fr", "Capteur de couple"),
            ("ja", "トルクセンサー"),
            ("ko", "토크 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Torque source",
        HashMap::from([
            ("en", "Torque source"),
            ("zh", "扭矩源"),
            ("de", "Drehmomentquelle"),
            ("es", "Fuente de par"),
            ("fr", "Source de couple"),
            ("ja", "トルク源"),
            ("ko", "토크원"),
        ]),
    );
    translation_map.set_translation_key(
        "Torsional spring",
        HashMap::from([
            ("en", "Torsional spring"),
            ("zh", "扭转弹簧"),
            ("de", "Torsionsfeder"),
            ("es", "Resorte de torsión"),
            ("fr", "Ressort de torsion"),
            ("ja", "ねじりばね"),
            ("ko", "비틀림 스프링"),
        ]),
    );
    translation_map.set_translation_key(
        "Transition edge",
        HashMap::from([
            ("en", "Transition edge"),
            ("zh", "转换边"),
            ("de", "Übergangskante"),
            ("es", "Arista de transición"),
            ("fr", "Transition"),
            ("ja", "遷移エッジ"),
            ("ko", "전이 에지"),
        ]),
    );
    translation_map.set_translation_key(
        "Translational lossless connector",
        HashMap::from([
            ("en", "Translational lossless connector"),
            ("zh", "平动无损连接器"),
            ("de", "Verlustfreier Translationsverbinder"),
            ("es", "Conector traslacional sin pérdidas"),
            ("fr", "Connecteur de translation sans perte"),
            ("ja", "並進無損失コネクタ"),
            ("ko", "병진 무손실 커넥터"),
        ]),
    );
    translation_map.set_translation_key(
        "Triple route",
        HashMap::from([
            ("en", "Triple route"),
            ("zh", "三路路由"),
            ("de", "Dreifach-Verteiler"),
            ("es", "Ruta triple"),
            ("fr", "Routage triple"),
            ("ja", "3系統ルート"),
            ("ko", "삼중 라우트"),
        ]),
    );
    translation_map.set_translation_key(
        "Turbulent orifice",
        HashMap::from([
            ("en", "Turbulent orifice"),
            ("zh", "湍流孔口"),
            ("de", "Turbulenzblende"),
            ("es", "Orificio turbulento"),
            ("fr", "Orifice turbulent"),
            ("ja", "乱流オリフィス"),
            ("ko", "난류 오리피스"),
        ]),
    );
    translation_map.set_translation_key(
        "Two-argument arctangent",
        HashMap::from([
            ("en", "Two-argument arctangent"),
            ("zh", "二元反正切"),
            ("de", "Zweiargument-Arkustangens"),
            ("es", "Arcotangente de dos argumentos"),
            ("fr", "Arc tangente à deux arguments"),
            ("ja", "2引数逆正接"),
            ("ko", "2인수 아크탄젠트"),
        ]),
    );
    translation_map.set_translation_key(
        "Unit delay",
        HashMap::from([
            ("en", "Unit delay"),
            ("zh", "单位延迟"),
            ("de", "Einheitsverzögerung"),
            ("es", "Retardo unitario"),
            ("fr", "Retard unitaire"),
            ("ja", "単位遅延"),
            ("ko", "단위 지연"),
        ]),
    );
    translation_map.set_translation_key(
        "Variable resistor",
        HashMap::from([
            ("en", "Variable resistor"),
            ("zh", "可变电阻"),
            ("de", "Variabler Widerstand"),
            ("es", "Resistencia variable"),
            ("fr", "Résistance variable"),
            ("ja", "可変抵抗"),
            ("ko", "가변 저항"),
        ]),
    );
    translation_map.set_translation_key(
        "Variable time delay",
        HashMap::from([
            ("en", "Variable time delay"),
            ("zh", "可变时间延迟"),
            ("de", "Variable Totzeit"),
            ("es", "Retardo de tiempo variable"),
            ("fr", "Retard temporel variable"),
            ("ja", "可変時間遅延"),
            ("ko", "가변 시간 지연"),
        ]),
    );
    translation_map.set_translation_key(
        "Variable-displacement motor",
        HashMap::from([
            ("en", "Variable-displacement motor"),
            ("zh", "变量马达"),
            ("de", "Motor mit variabler Verdrängung"),
            ("es", "Motor de desplazamiento variable"),
            ("fr", "Moteur à cylindrée variable"),
            ("ja", "可変変位モータ"),
            ("ko", "가변 배량 모터"),
        ]),
    );
    translation_map.set_translation_key(
        "Variable-displacement pump",
        HashMap::from([
            ("en", "Variable-displacement pump"),
            ("zh", "变量泵"),
            ("de", "Pumpe mit variabler Verdrängung"),
            ("es", "Bomba de desplazamiento variable"),
            ("fr", "Pompe à cylindrée variable"),
            ("ja", "可変変位ポンプ"),
            ("ko", "가변 배량 펌프"),
        ]),
    );
    translation_map.set_translation_key(
        "Velocity source",
        HashMap::from([
            ("en", "Velocity source"),
            ("zh", "速度源"),
            ("de", "Geschwindigkeitsquelle"),
            ("es", "Fuente de velocidad"),
            ("fr", "Source de vitesse"),
            ("ja", "速度源"),
            ("ko", "속도 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Voltage sensor",
        HashMap::from([
            ("en", "Voltage sensor"),
            ("zh", "电压传感器"),
            ("de", "Spannungssensor"),
            ("es", "Sensor de tensión"),
            ("fr", "Capteur de tension"),
            ("ja", "電圧センサー"),
            ("ko", "전압 센서"),
        ]),
    );
    translation_map.set_translation_key(
        "Voltage source",
        HashMap::from([
            ("en", "Voltage source"),
            ("zh", "电压源"),
            ("de", "Spannungsquelle"),
            ("es", "Fuente de tensión"),
            ("fr", "Source de tension"),
            ("ja", "電圧源"),
            ("ko", "전압 원천"),
        ]),
    );
    translation_map.set_translation_key(
        "Volume",
        HashMap::from([
            ("en", "Volume"),
            ("zh", "容积"),
            ("de", "Volumen"),
            ("es", "Volumen"),
            ("fr", "Volume"),
            ("ja", "容積"),
            ("ko", "체적"),
        ]),
    );
    translation_map.set_translation_key(
        "Worm drive",
        HashMap::from([
            ("en", "Worm drive"),
            ("zh", "蜗轮蜗杆传动"),
            ("de", "Schneckengetriebe"),
            ("es", "Transmisión de tornillo sin fin"),
            ("fr", "Transmission à vis sans fin"),
            ("ja", "ウォームドライブ"),
            ("ko", "웜 드라이브"),
        ]),
    );
    translation_map.set_translation_key(
        "Xor",
        HashMap::from([
            ("en", "Xor"),
            ("zh", "异或"),
            ("de", "Exklusiv-Oder"),
            ("es", "O exclusivo"),
            ("fr", "Ou exclusif"),
            ("ja", "排他的論理和"),
            ("ko", "배타적 논리합"),
        ]),
    );
}
