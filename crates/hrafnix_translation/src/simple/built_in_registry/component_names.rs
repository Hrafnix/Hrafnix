//! Built-in component names use their English strings as translation keys.

use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds simple translations for built-in component names.
#[allow(clippy::too_many_lines)] // Flat catalog table; grows with the built-in component set.
pub(super) fn add_component_names_translation_map(
    translation_map: &mut SharedStringTranslationMap,
) {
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
}
