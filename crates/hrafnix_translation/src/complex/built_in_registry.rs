use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for built-in registry validation messages to the provided translation map.
pub(crate) fn add_built_in_registry_translation_map(
    translation_map: &mut SharedStringTranslationMap,
) {
    translation_map.set_translation_key(
        "built_in_registry_lower_limit_exceeds_upper_limit",
        HashMap::from([
            ("en", "Lower limit must not exceed upper limit"),
            ("zh", "下限不能大于上限"),
            (
                "de",
                "Die untere Grenze darf die obere Grenze nicht überschreiten",
            ),
            (
                "es",
                "El límite inferior no debe superar el límite superior",
            ),
            (
                "fr",
                "La limite inférieure ne doit pas dépasser la limite supérieure",
            ),
            ("ja", "下限値は上限値を超えてはなりません"),
            ("ko", "하한은 상한을 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_minimum_output_exceeds_maximum_output",
        HashMap::from([
            ("en", "Minimum output must not exceed maximum output"),
            ("zh", "最小输出不能大于最大输出"),
            (
                "de",
                "Die minimale Ausgabe darf die maximale Ausgabe nicht überschreiten",
            ),
            ("es", "La salida mínima no debe superar la salida máxima"),
            (
                "fr",
                "La sortie minimale ne doit pas dépasser la sortie maximale",
            ),
            ("ja", "最小出力は最大出力を超えてはなりません"),
            ("ko", "최소 출력은 최대 출력을 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_dead_zone_start_exceeds_dead_zone_end",
        HashMap::from([
            ("en", "Dead zone start must not exceed dead zone end"),
            ("zh", "死区起点不能大于死区终点"),
            (
                "de",
                "Der Totzonenbeginn darf das Totzonenende nicht überschreiten",
            ),
            (
                "es",
                "El inicio de la zona muerta no debe superar el fin de la zona muerta",
            ),
            (
                "fr",
                "Le début de la zone morte ne doit pas dépasser la fin de la zone morte",
            ),
            (
                "ja",
                "デッドゾーン開始はデッドゾーン終了を超えてはなりません",
            ),
            ("ko", "데드존 시작은 데드존 끝을 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_start_time_less_than_stop_time",
        HashMap::from([
            ("en", "Start time must be less than stop time"),
            ("zh", "开始时间必须早于停止时间"),
            ("de", "Die Startzeit muss kleiner als die Stoppzeit sein"),
            (
                "es",
                "El tiempo de inicio debe ser menor que el tiempo de finalización",
            ),
            (
                "fr",
                "L’instant de début doit être inférieur à l’instant de fin",
            ),
            ("ja", "開始時刻は終了時刻より小さくなければなりません"),
            ("ko", "시작 시각은 종료 시각보다 작아야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_decrease_rate_exceeds_increase_rate",
        HashMap::from([
            (
                "en",
                "Maximum decrease rate must not exceed maximum increase rate",
            ),
            ("zh", "最大减小率不能大于最大增长率"),
            (
                "de",
                "Die maximale Abfallrate darf die maximale Anstiegsrate nicht überschreiten",
            ),
            (
                "es",
                "La tasa máxima de disminución no debe superar la tasa máxima de aumento",
            ),
            (
                "fr",
                "Le taux de diminution maximal ne doit pas dépasser le taux d’augmentation maximal",
            ),
            ("ja", "最大下降率は最大上昇率を超えてはなりません"),
            ("ko", "최대 감소율은 최대 증가율을 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_minimum_angle_exceeds_maximum_angle",
        HashMap::from([
            ("en", "Minimum angle must not exceed maximum angle"),
            ("zh", "最小角度不能大于最大角度"),
            (
                "de",
                "Der minimale Winkel darf den maximalen Winkel nicht überschreiten",
            ),
            ("es", "El ángulo mínimo no debe superar el ángulo máximo"),
            ("fr", "L’angle minimal ne doit pas dépasser l’angle maximal"),
            ("ja", "最小角度は最大角度を超えてはなりません"),
            ("ko", "최소 각도는 최대 각도를 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_minimum_position_exceeds_maximum_position",
        HashMap::from([
            ("en", "Minimum position must not exceed maximum position"),
            ("zh", "最小位置不能大于最大位置"),
            (
                "de",
                "Die minimale Position darf die maximale Position nicht überschreiten",
            ),
            (
                "es",
                "La posición mínima no debe superar la posición máxima",
            ),
            (
                "fr",
                "La position minimale ne doit pas dépasser la position maximale",
            ),
            ("ja", "最小位置は最大位置を超えてはなりません"),
            ("ko", "최소 위치는 최대 위치를 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_lower_threshold_exceeds_upper_threshold",
        HashMap::from([
            ("en", "Lower threshold must not exceed upper threshold"),
            ("zh", "下阈值不能大于上阈值"),
            (
                "de",
                "Der untere Schwellenwert darf den oberen Schwellenwert nicht überschreiten",
            ),
            (
                "es",
                "El umbral inferior no debe superar el umbral superior",
            ),
            (
                "fr",
                "Le seuil inférieur ne doit pas dépasser le seuil supérieur",
            ),
            ("ja", "下限しきい値は上限しきい値を超えてはなりません"),
            ("ko", "하한 임계값은 상한 임계값을 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_logical_low_not_less_than_logical_high",
        HashMap::from([
            ("en", "Logical low must be less than logical high"),
            ("zh", "逻辑低电平必须小于逻辑高电平"),
            (
                "de",
                "Der niedrige Logikpegel muss kleiner als der hohe Logikpegel sein",
            ),
            (
                "es",
                "El nivel lógico bajo debe ser menor que el nivel lógico alto",
            ),
            (
                "fr",
                "Le niveau logique bas doit être inférieur au niveau logique haut",
            ),
            ("ja", "論理ローは論理ハイより小さくなければなりません"),
            ("ko", "논리 로우는 논리 하이보다 작아야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_logical_low_not_less_than_threshold",
        HashMap::from([
            ("en", "Logical low must be less than logical threshold"),
            ("zh", "逻辑低电平必须小于逻辑阈值"),
            (
                "de",
                "Der niedrige Logikpegel muss kleiner als die Logikschwelle sein",
            ),
            (
                "es",
                "El nivel lógico bajo debe ser menor que el umbral lógico",
            ),
            (
                "fr",
                "Le niveau logique bas doit être inférieur au seuil logique",
            ),
            ("ja", "論理ローは論理しきい値より小さくなければなりません"),
            ("ko", "논리 로우는 논리 임계값보다 작아야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_logical_threshold_not_less_than_logical_high",
        HashMap::from([
            ("en", "Logical threshold must be less than logical high"),
            ("zh", "逻辑阈值必须小于逻辑高电平"),
            (
                "de",
                "Die Logikschwelle muss kleiner als der hohe Logikpegel sein",
            ),
            (
                "es",
                "El umbral lógico debe ser menor que el nivel lógico alto",
            ),
            (
                "fr",
                "Le seuil logique doit être inférieur au niveau logique haut",
            ),
            ("ja", "論理しきい値は論理ハイより小さくなければなりません"),
            ("ko", "논리 임계값은 논리 하이보다 작아야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_minimum_voltage_exceeds_maximum_voltage",
        HashMap::from([
            ("en", "Minimum voltage must not exceed maximum voltage"),
            ("zh", "最小电压不能大于最大电压"),
            (
                "de",
                "Die minimale Spannung darf die maximale Spannung nicht überschreiten",
            ),
            ("es", "La tensión mínima no debe superar la tensión máxima"),
            (
                "fr",
                "La tension minimale ne doit pas dépasser la tension maximale",
            ),
            ("ja", "最小電圧は最大電圧を超えてはなりません"),
            ("ko", "최소 전압은 최대 전압을 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_minimum_current_exceeds_maximum_current",
        HashMap::from([
            ("en", "Minimum current must not exceed maximum current"),
            ("zh", "最小电流不能大于最大电流"),
            (
                "de",
                "Der minimale Strom darf den maximalen Strom nicht überschreiten",
            ),
            (
                "es",
                "La corriente mínima no debe superar la corriente máxima",
            ),
            (
                "fr",
                "Le courant minimal ne doit pas dépasser le courant maximal",
            ),
            ("ja", "最小電流は最大電流を超えてはなりません"),
            ("ko", "최소 전류는 최대 전류를 초과할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_ball_screw_zero_lead",
        HashMap::from([
            ("en", "Ball screw lead must not be zero"),
            ("zh", "滚珠丝杠导程不得为零"),
            (
                "de",
                "Die Steigung des Kugelgewindetriebs darf nicht null sein",
            ),
            ("es", "El avance del husillo de bolas no puede ser cero"),
            ("fr", "Le pas de la vis à billes ne doit pas être nul"),
            ("ja", "ボールねじのリードをゼロにすることはできません"),
            ("ko", "볼 스크루의 리드는 0일 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_lookup_table_2d_invalid_grid",
        HashMap::from([
            ("en", "The 2D lookup table needs at least two coordinates on each axis and exactly one finite value for each pair"),
            ("zh", "二维查找表的每个轴至少需要两个坐标，每对坐标必须恰好对应一个有限值"),
            ("de", "Die 2D-Nachschlagetabelle benötigt mindestens zwei Koordinaten pro Achse und genau einen endlichen Wert pro Koordinatenpaar"),
            ("es", "La tabla de consulta 2D necesita al menos dos coordenadas por eje y exactamente un valor finito por par"),
            ("fr", "La table de correspondance 2D exige au moins deux coordonnées par axe et exactement une valeur finie par paire"),
            ("ja", "2次元ルックアップテーブルには、各軸に少なくとも2つの座標と、各座標の組に対してちょうど1つの有限値が必要です"),
            ("ko", "2차원 조회 테이블에는 축마다 두 개 이상의 좌표와 각 좌표 쌍에 정확히 하나의 유한한 값이 필요합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_lookup_table_3d_invalid_grid",
        HashMap::from([
            ("en", "The 3D lookup table needs at least two coordinates on each axis and exactly one finite value for each coordinate triple"),
            ("zh", "三维查找表的每个轴至少需要两个坐标，每组三个坐标必须恰好对应一个有限值"),
            ("de", "Die 3D-Nachschlagetabelle benötigt mindestens zwei Koordinaten pro Achse und genau einen endlichen Wert pro Koordinatentripel"),
            ("es", "La tabla de consulta 3D necesita al menos dos coordenadas por eje y exactamente un valor finito por cada terna de coordenadas"),
            ("fr", "La table de correspondance 3D exige au moins deux coordonnées par axe et exactement une valeur finie par triplet de coordonnées"),
            ("ja", "3次元ルックアップテーブルには、各軸に少なくとも2つの座標と、各座標の組に対してちょうど1つの有限値が必要です"),
            ("ko", "3차원 조회 테이블에는 축마다 두 개 이상의 좌표와 각 좌표 삼중항에 정확히 하나의 유한한 값이 필요합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_transfer_function_zero_denominator",
        HashMap::from([
            (
                "en",
                "At least one transfer function denominator coefficient must be non-zero",
            ),
            ("zh", "传递函数分母系数中至少有一个必须非零"),
            (
                "de",
                "Mindestens ein Nennerkoeffizient der Übertragungsfunktion muss ungleich null sein",
            ),
            (
                "es",
                "Al menos un coeficiente del denominador de la función de transferencia debe ser distinto de cero",
            ),
            (
                "fr",
                "Au moins un coefficient du dénominateur de la fonction de transfert doit être non nul",
            ),
            ("ja", "伝達関数の分母係数のうち少なくとも1つは0以外である必要があります"),
            ("ko", "전달 함수의 분모 계수 중 적어도 하나는 0이 아니어야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_simulation_not_implemented",
        HashMap::from([
            (
                "en",
                "Simulation implementation is not yet available for this component",
            ),
            ("zh", "该组件尚未提供模拟实现"),
            (
                "de",
                "Für diese Komponente ist noch keine Simulationsimplementierung verfügbar",
            ),
            (
                "es",
                "La implementación de simulación aún no está disponible para este componente",
            ),
            (
                "fr",
                "L’implémentation de simulation n’est pas encore disponible pour ce composant",
            ),
            (
                "ja",
                "このコンポーネントのシミュレーション実装はまだ利用できません",
            ),
            (
                "ko",
                "이 구성 요소에 대한 시뮬레이션 구현이 아직 제공되지 않습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_parameter_missing",
        HashMap::from([
            ("en", "Required component parameter is missing"),
            ("zh", "缺少必需的组件参数"),
            ("de", "Erforderlicher Komponentenparameter fehlt"),
            ("es", "Falta un parámetro obligatorio del componente"),
            ("fr", "Un paramètre obligatoire du composant est manquant"),
            ("ja", "必須のコンポーネントパラメーターが不足しています"),
            ("ko", "필수 구성 요소 매개변수가 누락되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_parameter_invalid_type",
        HashMap::from([
            ("en", "Component parameter has an invalid value type"),
            ("zh", "组件参数的值类型无效"),
            (
                "de",
                "Der Komponentenparameter hat einen ungültigen Werttyp",
            ),
            (
                "es",
                "El parámetro del componente tiene un tipo de valor no válido",
            ),
            (
                "fr",
                "Le paramètre du composant a un type de valeur non valide",
            ),
            ("ja", "コンポーネントパラメーターの値の型が無効です"),
            ("ko", "구성 요소 매개변수의 값 유형이 잘못되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "built_in_registry_simulation_non_finite",
        HashMap::from([
            ("en", "Component simulation produced a non-finite value"),
            ("zh", "组件模拟产生了非有限值"),
            (
                "de",
                "Die Komponentensimulation hat einen nicht endlichen Wert erzeugt",
            ),
            (
                "es",
                "La simulación del componente produjo un valor no finito",
            ),
            (
                "fr",
                "La simulation du composant a produit une valeur non finie",
            ),
            (
                "ja",
                "コンポーネントのシミュレーションで有限でない値が発生しました",
            ),
            (
                "ko",
                "구성 요소 시뮬레이션에서 유한하지 않은 값이 발생했습니다",
            ),
        ]),
    );
}
