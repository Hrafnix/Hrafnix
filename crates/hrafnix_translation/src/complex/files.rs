use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for file diagnostics to the provided translation map.
pub(crate) fn add_files_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "files_required_port_expansion_limit",
        HashMap::from([
            ("en", "Deriving required-port groups exceeds the limit of %{limit} total port entries"),
            ("zh", "推导必需端口组超过了总计 %{limit} 个端口条目的限制"),
            ("de", "Das Ableiten der Pflichtport-Gruppen überschreitet die Grenze von insgesamt %{limit} Porteinträgen"),
            ("es", "La derivación de grupos de puertos requeridos supera el límite de %{limit} entradas de puerto en total"),
            ("fr", "La dérivation des groupes de ports requis dépasse la limite de %{limit} entrées de port au total"),
            ("ja", "必須ポートグループの導出がポート項目の合計上限 %{limit} を超えています"),
            ("ko", "필수 포트 그룹 파생이 총 포트 항목 한도 %{limit}개를 초과합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_component_multi_port",
        HashMap::from([
            ("en", "Component port '%{port}' cannot be a multiport (%{type}); expose a single port and connect it to a nested multiport instead"),
            ("zh", "组件端口“%{port}”不能是多端口（%{type}）；请公开单端口，并将其连接到嵌套的多端口"),
            ("de", "Komponentenport '%{port}' darf kein Mehrfachport sein (%{type}); geben Sie stattdessen einen Einzelport frei und verbinden Sie ihn mit einem verschachtelten Mehrfachport"),
            ("es", "El puerto de componente '%{port}' no puede ser un puerto múltiple (%{type}); exponga un puerto único y conéctelo a un puerto múltiple anidado en su lugar"),
            ("fr", "Le port de composant '%{port}' ne peut pas être un port multiple (%{type}) ; exposez plutôt un port simple et connectez-le à un port multiple imbriqué"),
            ("ja", "コンポーネントポート '%{port}' はマルチポート（%{type}）にできません。代わりに単一ポートを公開し、入れ子のマルチポートに接続してください"),
            ("ko", "구성 요소 포트 '%{port}'은(는) 다중 포트(%{type})일 수 없습니다. 대신 단일 포트를 노출하고 중첩된 다중 포트에 연결하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "files_required_ports_unconnected",
        HashMap::from([
            ("en", "Component '%{component}' requires a connection to at least one of these ports: %{ports}"),
            ("zh", "组件“%{component}”需要连接到以下至少一个端口：%{ports}"),
            ("de", "Komponente '%{component}' benötigt eine Verbindung zu mindestens einem dieser Ports: %{ports}"),
            ("es", "El componente '%{component}' requiere una conexión a al menos uno de estos puertos: %{ports}"),
            ("fr", "Le composant '%{component}' nécessite une connexion à au moins un de ces ports : %{ports}"),
            ("ja", "コンポーネント '%{component}' は次のポートの少なくとも1つへの接続が必要です: %{ports}"),
            ("ko", "구성 요소 '%{component}'은(는) 다음 포트 중 하나 이상에 연결되어야 합니다: %{ports}"),
        ]),
    );
    translation_map.set_translation_key(
        "files_required_ports_exposed_type_mismatch",
        HashMap::from([
            ("en", "Component '%{component}' requires a connection to at least one of these ports: %{ports}. They reach only exposed ports of an incompatible type (%{exposed}); requirements are inherited only through exposed ports of the same role and domain"),
            ("zh", "组件“%{component}”需要连接到以下至少一个端口：%{ports}。它们只连接到类型不兼容的公开端口（%{exposed}）；必需端口要求只能通过角色和域相同的公开端口继承"),
            ("de", "Komponente '%{component}' benötigt eine Verbindung zu mindestens einem dieser Ports: %{ports}. Sie erreichen nur freigegebene Ports eines inkompatiblen Typs (%{exposed}); Anforderungen werden nur über freigegebene Ports mit derselben Rolle und Domäne geerbt"),
            ("es", "El componente '%{component}' requiere una conexión a al menos uno de estos puertos: %{ports}. Solo llegan a puertos expuestos de un tipo incompatible (%{exposed}); los requisitos solo se heredan a través de puertos expuestos con el mismo rol y dominio"),
            ("fr", "Le composant '%{component}' nécessite une connexion à au moins un de ces ports : %{ports}. Ils n’atteignent que des ports exposés d’un type incompatible (%{exposed}) ; les exigences ne sont héritées que par des ports exposés de même rôle et de même domaine"),
            ("ja", "コンポーネント '%{component}' は次のポートの少なくとも1つへの接続が必要です: %{ports}。これらは互換性のない型の公開ポート（%{exposed}）にしか到達しません。要件は役割とドメインが同じ公開ポートを通じてのみ継承されます"),
            ("ko", "구성 요소 '%{component}'은(는) 다음 포트 중 하나 이상에 연결되어야 합니다: %{ports}. 이 포트들은 호환되지 않는 유형의 노출 포트(%{exposed})에만 연결됩니다. 요구 사항은 역할과 도메인이 같은 노출 포트를 통해서만 상속됩니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_invalid_required_port_group",
        HashMap::from([
            ("en", "Invalid required-port group on component '%{component}': %{ports}. Groups must be nonempty, contain unique existing required ports of the same type, and not duplicate or contain another group"),
            ("zh", "组件“%{component}”的必需端口组无效：%{ports}。组必须非空，包含唯一、已存在且类型相同的必需端口，且不能与其他组重复或相互包含"),
            ("de", "Ungültige Pflichtport-Gruppe an Komponente '%{component}': %{ports}. Gruppen dürfen nicht leer sein, müssen eindeutige vorhandene Pflichtports desselben Typs enthalten und dürfen keine andere Gruppe duplizieren oder enthalten"),
            ("es", "Grupo de puertos requeridos no válido en el componente '%{component}': %{ports}. Los grupos deben ser no vacíos, contener puertos requeridos existentes, únicos y del mismo tipo, y no duplicar ni contener otro grupo"),
            ("fr", "Groupe de ports requis invalide sur le composant '%{component}' : %{ports}. Les groupes doivent être non vides, contenir des ports requis existants, uniques et de même type, et ne pas dupliquer ni contenir un autre groupe"),
            ("ja", "コンポーネント '%{component}' の必須ポートグループが無効です: %{ports}。グループは空でなく、同じ型の既存の必須ポートを一意に含み、他のグループと重複または包含関係にあってはなりません"),
            ("ko", "구성 요소 '%{component}'의 필수 포트 그룹이 잘못되었습니다: %{ports}. 그룹은 비어 있지 않아야 하며 같은 유형의 기존 필수 포트를 중복 없이 포함하고 다른 그룹과 중복되거나 포함 관계여서는 안 됩니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_component_builtin_icon",
        HashMap::from([
            ("en", "Component file icons must reference a file because component files have no built-in source"),
            ("zh", "组件文件的图标必须引用文件，因为组件文件没有内置来源"),
            ("de", "Symbole von Komponentendateien müssen auf eine Datei verweisen, da Komponentendateien keine integrierte Quelle haben"),
            ("es", "Los iconos de los archivos de componente deben hacer referencia a un archivo porque los archivos de componente no tienen un origen integrado"),
            ("fr", "Les icônes des fichiers de composant doivent référencer un fichier, car les fichiers de composant n’ont pas de source intégrée"),
            ("ja", "コンポーネントファイルには組み込みソースがないため、アイコンはファイルを参照する必要があります"),
            ("ko", "구성 요소 파일에는 기본 제공 소스가 없으므로 아이콘은 파일을 참조해야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_component_instance_builtin_icon",
        HashMap::from([
            ("en", "Component '%{component}' uses a built-in icon, but its source is not a built-in component"),
            ("zh", "组件“%{component}”使用内置图标，但其来源不是内置组件"),
            ("de", "Komponente '%{component}' verwendet ein integriertes Symbol, ihre Quelle ist jedoch keine integrierte Komponente"),
            ("es", "El componente '%{component}' usa un icono integrado, pero su origen no es un componente integrado"),
            ("fr", "Le composant '%{component}' utilise une icône intégrée, mais sa source n’est pas un composant intégré"),
            ("ja", "コンポーネント '%{component}' は組み込みアイコンを使用していますが、ソースが組み込みコンポーネントではありません"),
            ("ko", "구성 요소 '%{component}'은(는) 기본 제공 아이콘을 사용하지만 소스가 기본 제공 구성 요소가 아닙니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_component_dimensions_too_small",
        HashMap::from([
            (
                "en",
                "Component dimensions %{width}x%{height} must be at least %{minimum}x%{minimum}",
            ),
            (
                "zh",
                "组件尺寸 %{width}x%{height} 必须至少为 %{minimum}x%{minimum}",
            ),
            (
                "de",
                "Komponentenabmessungen %{width}x%{height} müssen mindestens %{minimum}x%{minimum} betragen",
            ),
            (
                "es",
                "Las dimensiones del componente %{width}x%{height} deben ser de al menos %{minimum}x%{minimum}",
            ),
            (
                "fr",
                "Les dimensions du composant %{width}x%{height} doivent être d’au moins %{minimum}x%{minimum}",
            ),
            (
                "ja",
                "コンポーネントのサイズ %{width}x%{height} は少なくとも %{minimum}x%{minimum} である必要があります",
            ),
            (
                "ko",
                "구성 요소 크기 %{width}x%{height}은(는) 최소 %{minimum}x%{minimum} 이상이어야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_component_instance_dimensions_too_small",
        HashMap::from([
            (
                "en",
                "Component '%{component}' dimensions %{width}x%{height} must be at least %{minimum}x%{minimum}",
            ),
            (
                "zh",
                "组件“%{component}”的尺寸 %{width}x%{height} 必须至少为 %{minimum}x%{minimum}",
            ),
            (
                "de",
                "Die Abmessungen %{width}x%{height} der Komponente '%{component}' müssen mindestens %{minimum}x%{minimum} betragen",
            ),
            (
                "es",
                "Las dimensiones %{width}x%{height} del componente '%{component}' deben ser de al menos %{minimum}x%{minimum}",
            ),
            (
                "fr",
                "Les dimensions %{width}x%{height} du composant '%{component}' doivent être d’au moins %{minimum}x%{minimum}",
            ),
            (
                "ja",
                "コンポーネント '%{component}' のサイズ %{width}x%{height} は少なくとも %{minimum}x%{minimum} である必要があります",
            ),
            (
                "ko",
                "구성 요소 '%{component}'의 크기 %{width}x%{height}은(는) 최소 %{minimum}x%{minimum} 이상이어야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_canvas_overlap",
        HashMap::from([
            ("en", "Canvas elements '%{first}' and '%{second}' overlap"),
            ("zh", "画布元素“%{first}”与“%{second}”重叠"),
            (
                "de",
                "Leinwandelemente '%{first}' und '%{second}' überlappen sich",
            ),
            (
                "es",
                "Los elementos del lienzo '%{first}' y '%{second}' se superponen",
            ),
            (
                "fr",
                "Les éléments du canevas '%{first}' et '%{second}' se chevauchent",
            ),
            (
                "ja",
                "キャンバス要素 '%{first}' と '%{second}' が重なっています",
            ),
            (
                "ko",
                "캔버스 요소 '%{first}'와(과) '%{second}'이(가) 겹칩니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_connection_unknown_component",
        HashMap::from([
            (
                "en",
                "Connection references unknown component '%{component}'",
            ),
            ("zh", "连接引用了未知组件“%{component}”"),
            (
                "de",
                "Verbindung verweist auf unbekannte Komponente '%{component}'",
            ),
            (
                "es",
                "La conexión hace referencia al componente desconocido '%{component}'",
            ),
            (
                "fr",
                "La connexion référence le composant inconnu '%{component}'",
            ),
            (
                "ja",
                "接続が不明なコンポーネント '%{component}' を参照しています",
            ),
            (
                "ko",
                "연결이 알 수 없는 구성 요소 '%{component}'을(를) 참조합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_connection_unknown_port",
        HashMap::from([
            (
                "en",
                "Connection references unknown port '%{port}' on component '%{component}'",
            ),
            ("zh", "连接引用了组件“%{component}”上的未知端口“%{port}”"),
            (
                "de",
                "Verbindung verweist auf unbekannten Port '%{port}' der Komponente '%{component}'",
            ),
            (
                "es",
                "La conexión hace referencia al puerto desconocido '%{port}' del componente '%{component}'",
            ),
            (
                "fr",
                "La connexion référence le port inconnu '%{port}' du composant '%{component}'",
            ),
            (
                "ja",
                "接続がコンポーネント '%{component}' の不明なポート '%{port}' を参照しています",
            ),
            (
                "ko",
                "연결이 구성 요소 '%{component}'의 알 수 없는 포트 '%{port}'을(를) 참조합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_connection_self",
        HashMap::from([
            ("en", "Port '%{component}.%{port}' cannot connect to itself"),
            ("zh", "端口“%{component}.%{port}”不能连接到自身"),
            (
                "de",
                "Port '%{component}.%{port}' kann nicht mit sich selbst verbunden werden",
            ),
            (
                "es",
                "El puerto '%{component}.%{port}' no puede conectarse consigo mismo",
            ),
            (
                "fr",
                "Le port '%{component}.%{port}' ne peut pas être connecté à lui-même",
            ),
            (
                "ja",
                "ポート '%{component}.%{port}' を自身に接続することはできません",
            ),
            (
                "ko",
                "포트 '%{component}.%{port}'은(는) 자기 자신에 연결할 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_connection_duplicate",
        HashMap::from([
            (
                "en",
                "Duplicate connection between '%{source_component}.%{source_port}' and '%{destination_component}.%{destination_port}'",
            ),
            (
                "zh",
                "“%{source_component}.%{source_port}”与“%{destination_component}.%{destination_port}”之间存在重复连接",
            ),
            (
                "de",
                "Doppelte Verbindung zwischen '%{source_component}.%{source_port}' und '%{destination_component}.%{destination_port}'",
            ),
            (
                "es",
                "Conexión duplicada entre '%{source_component}.%{source_port}' y '%{destination_component}.%{destination_port}'",
            ),
            (
                "fr",
                "Connexion en double entre '%{source_component}.%{source_port}' et '%{destination_component}.%{destination_port}'",
            ),
            (
                "ja",
                "'%{source_component}.%{source_port}' と '%{destination_component}.%{destination_port}' の間に重複した接続があります",
            ),
            (
                "ko",
                "'%{source_component}.%{source_port}'와(과) '%{destination_component}.%{destination_port}' 사이에 중복된 연결이 있습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_connection_incompatible_ports",
        HashMap::from([
            (
                "en",
                "Ports '%{source_component}.%{source_port}' and '%{destination_component}.%{destination_port}' have incompatible types",
            ),
            (
                "zh",
                "端口“%{source_component}.%{source_port}”与“%{destination_component}.%{destination_port}”的类型不兼容",
            ),
            (
                "de",
                "Ports '%{source_component}.%{source_port}' und '%{destination_component}.%{destination_port}' haben inkompatible Typen",
            ),
            (
                "es",
                "Los puertos '%{source_component}.%{source_port}' y '%{destination_component}.%{destination_port}' tienen tipos incompatibles",
            ),
            (
                "fr",
                "Les ports '%{source_component}.%{source_port}' et '%{destination_component}.%{destination_port}' ont des types incompatibles",
            ),
            (
                "ja",
                "ポート '%{source_component}.%{source_port}' と '%{destination_component}.%{destination_port}' の型に互換性がありません",
            ),
            (
                "ko",
                "포트 '%{source_component}.%{source_port}'와(과) '%{destination_component}.%{destination_port}'의 유형이 호환되지 않습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_invalid_port_kind",
        HashMap::from([
            ("en", "Port type '%{type}' does not support kind '%{kind}'"),
            ("zh", "端口类型“%{type}”不支持种类“%{kind}”"),
            (
                "de",
                "Porttyp '%{type}' unterstützt die Art '%{kind}' nicht",
            ),
            (
                "es",
                "El tipo de puerto '%{type}' no admite la clase '%{kind}'",
            ),
            (
                "fr",
                "Le type de port '%{type}' ne prend pas en charge la catégorie '%{kind}'",
            ),
            (
                "ja",
                "ポートタイプ '%{type}' は種類 '%{kind}' をサポートしていません",
            ),
            (
                "ko",
                "포트 유형 '%{type}'은(는) 종류 '%{kind}'을(를) 지원하지 않습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_unknown_port_type",
        HashMap::from([
            ("en", "Port '%{key}' has an unknown type"),
            ("zh", "端口“%{key}”的类型未知"),
            ("de", "Port '%{key}' hat einen unbekannten Typ"),
            ("es", "El puerto '%{key}' tiene un tipo desconocido"),
            ("fr", "Le port '%{key}' a un type inconnu"),
            ("ja", "ポート '%{key}' のタイプが不明です"),
            ("ko", "포트 '%{key}'의 유형을 알 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_port_id",
        HashMap::from([
            ("en", "Duplicate port ID '%{key}'"),
            ("zh", "端口标识符“%{key}”重复"),
            ("de", "Doppelte Port-ID '%{key}'"),
            ("es", "ID de puerto duplicado '%{key}'"),
            ("fr", "Identifiant de port en double '%{key}'"),
            ("ja", "ポート ID '%{key}' が重複しています"),
            ("ko", "중복된 포트 ID '%{key}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_interface_component_port",
        HashMap::from([
            ("en", "Duplicate interface component for port '%{key}'"),
            ("zh", "端口“%{key}”的接口组件重复"),
            ("de", "Doppelte Schnittstellenkomponente für Port '%{key}'"),
            (
                "es",
                "Componente de interfaz duplicado para el puerto '%{key}'",
            ),
            (
                "fr",
                "Composant d’interface en double pour le port '%{key}'",
            ),
            (
                "ja",
                "ポート '%{key}' に対するインターフェースコンポーネントが重複しています",
            ),
            (
                "ko",
                "포트 '%{key}'에 대한 인터페이스 구성 요소가 중복되었습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_invalid_file_name",
        HashMap::from([
            (
                "en",
                "File name '%{path}' must be 1-64 lowercase letters, digits, underscores, or hyphens starting with a letter, followed by '.%{extension}', and must not be a reserved device name",
            ),
            (
                "zh",
                "文件名“%{path}”必须由 1-64 个小写字母、数字、下划线或连字符组成并以字母开头，后接“.%{extension}”，且不能是保留设备名",
            ),
            (
                "de",
                "Dateiname '%{path}' muss aus 1-64 Kleinbuchstaben, Ziffern, Unterstrichen oder Bindestrichen bestehen, mit einem Buchstaben beginnen, auf '.%{extension}' enden und darf kein reservierter Gerätename sein",
            ),
            (
                "es",
                "El nombre de archivo '%{path}' debe tener de 1 a 64 letras minúsculas, dígitos, guiones bajos o guiones, empezar por una letra, terminar en '.%{extension}' y no ser un nombre de dispositivo reservado",
            ),
            (
                "fr",
                "Le nom de fichier '%{path}' doit comporter de 1 à 64 lettres minuscules, chiffres, traits de soulignement ou tirets, commencer par une lettre, se terminer par '.%{extension}' et ne pas être un nom de périphérique réservé",
            ),
            (
                "ja",
                "ファイル名 '%{path}' は英小文字で始まる 1-64 文字の英小文字・数字・アンダースコア・ハイフンに '.%{extension}' を付けた形式で、予約済みデバイス名であってはなりません",
            ),
            (
                "ko",
                "파일 이름 '%{path}'은(는) 소문자로 시작하는 1-64자의 소문자, 숫자, 밑줄 또는 하이픈 뒤에 '.%{extension}'이(가) 와야 하며 예약된 장치 이름이 아니어야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_invalid_component_source_path",
        HashMap::from([
            (
                "en",
                "Component '%{component}' source file name '%{path}' must be 1-64 lowercase letters, digits, underscores, or hyphens starting with a letter, followed by '.hxc', and must not be a reserved device name",
            ),
            (
                "zh",
                "组件“%{component}”的源文件名“%{path}”必须由 1-64 个小写字母、数字、下划线或连字符组成并以字母开头，后接“.hxc”，且不能是保留设备名",
            ),
            (
                "de",
                "Der Quelldateiname '%{path}' der Komponente '%{component}' muss aus 1-64 Kleinbuchstaben, Ziffern, Unterstrichen oder Bindestrichen bestehen, mit einem Buchstaben beginnen, auf '.hxc' enden und darf kein reservierter Gerätename sein",
            ),
            (
                "es",
                "El nombre de archivo de origen '%{path}' del componente '%{component}' debe tener de 1 a 64 letras minúsculas, dígitos, guiones bajos o guiones, empezar por una letra, terminar en '.hxc' y no ser un nombre de dispositivo reservado",
            ),
            (
                "fr",
                "Le nom de fichier source '%{path}' du composant '%{component}' doit comporter de 1 à 64 lettres minuscules, chiffres, traits de soulignement ou tirets, commencer par une lettre, se terminer par '.hxc' et ne pas être un nom de périphérique réservé",
            ),
            (
                "ja",
                "コンポーネント '%{component}' のソースファイル名 '%{path}' は英小文字で始まる 1-64 文字の英小文字・数字・アンダースコア・ハイフンに '.hxc' を付けた形式で、予約済みデバイス名であってはなりません",
            ),
            (
                "ko",
                "구성 요소 '%{component}'의 소스 파일 이름 '%{path}'은(는) 소문자로 시작하는 1-64자의 소문자, 숫자, 밑줄 또는 하이픈 뒤에 '.hxc'이(가) 와야 하며 예약된 장치 이름이 아니어야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_invalid_component_icon_path",
        HashMap::from([
            (
                "en",
                "Component icon file name '%{path}' must be 1-64 lowercase letters, digits, underscores, or hyphens starting with a letter, followed by '.svg' or '.png', and must not be a reserved device name",
            ),
            (
                "zh",
                "组件图标文件名“%{path}”必须由 1-64 个小写字母、数字、下划线或连字符组成并以字母开头，后接“.svg”或“.png”，且不能是保留设备名",
            ),
            (
                "de",
                "Der Symboldateiname '%{path}' der Komponente muss aus 1-64 Kleinbuchstaben, Ziffern, Unterstrichen oder Bindestrichen bestehen, mit einem Buchstaben beginnen, auf '.svg' oder '.png' enden und darf kein reservierter Gerätename sein",
            ),
            (
                "es",
                "El nombre de archivo de icono '%{path}' del componente debe tener de 1 a 64 letras minúsculas, dígitos, guiones bajos o guiones, empezar por una letra, terminar en '.svg' o '.png' y no ser un nombre de dispositivo reservado",
            ),
            (
                "fr",
                "Le nom de fichier d’icône '%{path}' du composant doit comporter de 1 à 64 lettres minuscules, chiffres, traits de soulignement ou tirets, commencer par une lettre, se terminer par '.svg' ou '.png' et ne pas être un nom de périphérique réservé",
            ),
            (
                "ja",
                "コンポーネントのアイコンファイル名 '%{path}' は英小文字で始まる 1-64 文字の英小文字・数字・アンダースコア・ハイフンに '.svg' または '.png' を付けた形式で、予約済みデバイス名であってはなりません",
            ),
            (
                "ko",
                "구성 요소 아이콘 파일 이름 '%{path}'은(는) 소문자로 시작하는 1-64자의 소문자, 숫자, 밑줄 또는 하이픈 뒤에 '.svg' 또는 '.png'이(가) 와야 하며 예약된 장치 이름이 아니어야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_invalid_component_instance_icon_path",
        HashMap::from([
            (
                "en",
                "Component '%{component}' icon file name '%{path}' must be 1-64 lowercase letters, digits, underscores, or hyphens starting with a letter, followed by '.svg' or '.png', and must not be a reserved device name",
            ),
            (
                "zh",
                "组件“%{component}”的图标文件名“%{path}”必须由 1-64 个小写字母、数字、下划线或连字符组成并以字母开头，后接“.svg”或“.png”，且不能是保留设备名",
            ),
            (
                "de",
                "Der Symboldateiname '%{path}' der Komponente '%{component}' muss aus 1-64 Kleinbuchstaben, Ziffern, Unterstrichen oder Bindestrichen bestehen, mit einem Buchstaben beginnen, auf '.svg' oder '.png' enden und darf kein reservierter Gerätename sein",
            ),
            (
                "es",
                "El nombre de archivo de icono '%{path}' del componente '%{component}' debe tener de 1 a 64 letras minúsculas, dígitos, guiones bajos o guiones, empezar por una letra, terminar en '.svg' o '.png' y no ser un nombre de dispositivo reservado",
            ),
            (
                "fr",
                "Le nom de fichier d’icône '%{path}' du composant '%{component}' doit comporter de 1 à 64 lettres minuscules, chiffres, traits de soulignement ou tirets, commencer par une lettre, se terminer par '.svg' ou '.png' et ne pas être un nom de périphérique réservé",
            ),
            (
                "ja",
                "コンポーネント '%{component}' のアイコンファイル名 '%{path}' は英小文字で始まる 1-64 文字の英小文字・数字・アンダースコア・ハイフンに '.svg' または '.png' を付けた形式で、予約済みデバイス名であってはなりません",
            ),
            (
                "ko",
                "구성 요소 '%{component}'의 아이콘 파일 이름 '%{path}'은(는) 소문자로 시작하는 1-64자의 소문자, 숫자, 밑줄 또는 하이픈 뒤에 '.svg' 또는 '.png'이(가) 와야 하며 예약된 장치 이름이 아니어야 합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_component_source_mismatch",
        HashMap::from([
            (
                "en",
                "Component source does not match destination '%{path}'; expected local file '%{expected}'",
            ),
            (
                "zh",
                "组件源与目标“%{path}”不匹配；应为本地文件“%{expected}”",
            ),
            (
                "de",
                "Komponentenquelle stimmt nicht mit dem Ziel '%{path}' überein; lokale Datei '%{expected}' erwartet",
            ),
            (
                "es",
                "El origen del componente no coincide con el destino '%{path}'; se esperaba el archivo local '%{expected}'",
            ),
            (
                "fr",
                "La source du composant ne correspond pas à la destination '%{path}' ; fichier local '%{expected}' attendu",
            ),
            (
                "ja",
                "コンポーネントのソースが保存先 '%{path}' と一致しません。ローカルファイル '%{expected}' が必要です",
            ),
            (
                "ko",
                "구성 요소 소스가 대상 '%{path}'와(과) 일치하지 않습니다. 로컬 파일 '%{expected}'이(가) 필요합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_interface_component_unknown_port",
        HashMap::from([
            ("en", "Interface component references unknown port '%{key}'"),
            ("zh", "接口组件引用了未知端口“%{key}”"),
            (
                "de",
                "Schnittstellenkomponente verweist auf unbekannten Port '%{key}'",
            ),
            (
                "es",
                "El componente de interfaz hace referencia al puerto desconocido '%{key}'",
            ),
            (
                "fr",
                "Le composant d’interface référence le port inconnu '%{key}'",
            ),
            (
                "ja",
                "インターフェースコンポーネントが不明なポート '%{key}' を参照しています",
            ),
            (
                "ko",
                "인터페이스 구성 요소가 알 수 없는 포트 '%{key}'을(를) 참조합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_replaced_sync_failed",
        HashMap::from([
            ("en", "File '%{path}' has been replaced, but syncing its parent directory failed; persistence across a crash is uncertain"),
            ("zh", "文件“%{path}”已被替换，但其父目录同步失败；无法确定崩溃后数据是否持久保存"),
            ("de", "Datei '%{path}' wurde ersetzt, aber das Synchronisieren des übergeordneten Verzeichnisses ist fehlgeschlagen; die dauerhafte Speicherung bei einem Absturz ist ungewiss"),
            ("es", "El archivo '%{path}' se ha reemplazado, pero no se pudo sincronizar su directorio padre; no se garantiza la persistencia en caso de fallo"),
            ("fr", "Le fichier '%{path}' a été remplacé, mais la synchronisation de son répertoire parent a échoué ; la persistance en cas de panne est incertaine"),
            ("ja", "ファイル '%{path}' は置き換えられましたが、親ディレクトリの同期に失敗しました。クラッシュ後のデータ保持は保証できません"),
            ("ko", "파일 '%{path}'이(가) 교체되었지만 상위 디렉터리 동기화에 실패했습니다. 비정상 종료 시 데이터 보존이 확실하지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_requires_newer_hrafnix",
        HashMap::from([
            ("en", "'%{path}' requires Hrafnix %{required} or newer, but this is Hrafnix %{current}"),
            ("zh", "“%{path}”需要 Hrafnix %{required} 或更高版本，但当前为 Hrafnix %{current}"),
            ("de", "'%{path}' erfordert Hrafnix %{required} oder neuer, dies ist jedoch Hrafnix %{current}"),
            ("es", "'%{path}' requiere Hrafnix %{required} o posterior, pero esta versión es Hrafnix %{current}"),
            ("fr", "'%{path}' nécessite Hrafnix %{required} ou une version ultérieure, mais il s’agit de Hrafnix %{current}"),
            ("ja", "'%{path}' には Hrafnix %{required} 以降が必要ですが、これは Hrafnix %{current} です"),
            ("ko", "'%{path}'에는 Hrafnix %{required} 이상이 필요하지만 현재 Hrafnix %{current}입니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_error",
        HashMap::from([
            ("en", "File I/O error for '%{path}'"),
            ("zh", "文件“%{path}”发生输入/输出错误"),
            ("de", "Datei-E/A-Fehler bei '%{path}'"),
            ("es", "Error de E/S en el archivo '%{path}'"),
            ("fr", "Erreur d’entrée/sortie du fichier '%{path}'"),
            ("ja", "ファイル '%{path}' の入出力エラー"),
            ("ko", "파일 '%{path}'의 입출력 오류"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_not_found",
        HashMap::from([
            ("en", "File or directory not found: '%{path}'"),
            ("zh", "找不到文件或目录：“%{path}”"),
            ("de", "Datei oder Verzeichnis nicht gefunden: '%{path}'"),
            ("es", "No se encuentra el archivo o directorio: '%{path}'"),
            ("fr", "Fichier ou répertoire introuvable : '%{path}'"),
            (
                "ja",
                "ファイルまたはディレクトリが見つかりません: '%{path}'",
            ),
            ("ko", "파일 또는 디렉터리를 찾을 수 없습니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_empty_constraint_expression",
        HashMap::from([
            ("en", "Constraint expression must not be empty."),
            ("zh", "约束表达式不能为空。"),
            ("de", "Der Einschränkungsausdruck darf nicht leer sein."),
            ("es", "La expresión de restricción no puede estar vacía."),
            ("fr", "L’expression de contrainte ne doit pas être vide."),
            ("ja", "制約式を空にすることはできません。"),
            ("ko", "제약 조건 식은 비어 있을 수 없습니다."),
        ]),
    );
    translation_map.set_translation_key(
        "files_empty_constraint_message",
        HashMap::from([
            ("en", "Constraint message must not be empty."),
            ("zh", "约束消息不能为空。"),
            ("de", "Die Einschränkungsmeldung darf nicht leer sein."),
            ("es", "El mensaje de restricción no puede estar vacío."),
            ("fr", "Le message de contrainte ne doit pas être vide."),
            ("ja", "制約メッセージを空にすることはできません。"),
            ("ko", "제약 조건 메시지는 비어 있을 수 없습니다."),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_permission_denied",
        HashMap::from([
            ("en", "Permission denied for '%{path}'"),
            ("zh", "没有访问“%{path}”的权限"),
            ("de", "Zugriff auf '%{path}' verweigert"),
            ("es", "Permiso denegado para '%{path}'"),
            ("fr", "Accès refusé à '%{path}'"),
            ("ja", "'%{path}' へのアクセスが拒否されました"),
            ("ko", "'%{path}'에 대한 접근 권한이 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_not_a_file",
        HashMap::from([
            ("en", "Path is not a file: '%{path}'"),
            ("zh", "路径不是文件：“%{path}”"),
            ("de", "Pfad ist keine Datei: '%{path}'"),
            ("es", "La ruta no es un archivo: '%{path}'"),
            ("fr", "Le chemin n’est pas un fichier : '%{path}'"),
            ("ja", "パスはファイルではありません: '%{path}'"),
            ("ko", "경로가 파일이 아닙니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_connection_refused",
        HashMap::from([
            ("en", "Connection refused while accessing '%{path}'"),
            ("zh", "访问“%{path}”时连接被拒绝"),
            ("de", "Verbindung beim Zugriff auf '%{path}' verweigert"),
            ("es", "Conexión rechazada al acceder a '%{path}'"),
            ("fr", "Connexion refusée lors de l’accès à '%{path}'"),
            ("ja", "'%{path}' へのアクセス中に接続が拒否されました"),
            ("ko", "'%{path}'에 접근하는 동안 연결이 거부되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_connection_reset",
        HashMap::from([
            ("en", "Connection reset while accessing '%{path}'"),
            ("zh", "访问“%{path}”时连接被重置"),
            ("de", "Verbindung beim Zugriff auf '%{path}' zurückgesetzt"),
            ("es", "Conexión restablecida al acceder a '%{path}'"),
            ("fr", "Connexion réinitialisée lors de l’accès à '%{path}'"),
            ("ja", "'%{path}' へのアクセス中に接続がリセットされました"),
            ("ko", "'%{path}'에 접근하는 동안 연결이 재설정되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_host_unreachable",
        HashMap::from([
            ("en", "Remote host is unreachable while accessing '%{path}'"),
            ("zh", "访问“%{path}”时无法连接远程主机"),
            (
                "de",
                "Entfernter Rechner beim Zugriff auf '%{path}' nicht erreichbar",
            ),
            ("es", "El host remoto es inaccesible al acceder a '%{path}'"),
            (
                "fr",
                "Hôte distant inaccessible lors de l’accès à '%{path}'",
            ),
            (
                "ja",
                "'%{path}' へのアクセス中にリモートホストに到達できません",
            ),
            (
                "ko",
                "'%{path}'에 접근하는 동안 원격 호스트에 연결할 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_network_unreachable",
        HashMap::from([
            ("en", "Network is unreachable while accessing '%{path}'"),
            ("zh", "访问“%{path}”时网络不可达"),
            ("de", "Netzwerk beim Zugriff auf '%{path}' nicht erreichbar"),
            ("es", "La red es inaccesible al acceder a '%{path}'"),
            ("fr", "Réseau inaccessible lors de l’accès à '%{path}'"),
            (
                "ja",
                "'%{path}' へのアクセス中にネットワークに到達できません",
            ),
            (
                "ko",
                "'%{path}'에 접근하는 동안 네트워크에 연결할 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_connection_aborted",
        HashMap::from([
            ("en", "Connection aborted while accessing '%{path}'"),
            ("zh", "访问“%{path}”时连接被中止"),
            ("de", "Verbindung beim Zugriff auf '%{path}' abgebrochen"),
            ("es", "Conexión interrumpida al acceder a '%{path}'"),
            ("fr", "Connexion interrompue lors de l’accès à '%{path}'"),
            ("ja", "'%{path}' へのアクセス中に接続が中断されました"),
            ("ko", "'%{path}'에 접근하는 동안 연결이 중단되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_not_connected",
        HashMap::from([
            ("en", "No network connection for '%{path}'"),
            ("zh", "“%{path}”没有网络连接"),
            ("de", "Keine Netzwerkverbindung für '%{path}'"),
            ("es", "No hay conexión de red para '%{path}'"),
            ("fr", "Aucune connexion réseau pour '%{path}'"),
            ("ja", "'%{path}' のネットワーク接続がありません"),
            ("ko", "'%{path}'에 대한 네트워크 연결이 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_address_in_use",
        HashMap::from([
            ("en", "Network address is already in use for '%{path}'"),
            ("zh", "“%{path}”的网络地址已被占用"),
            ("de", "Netzwerkadresse für '%{path}' wird bereits verwendet"),
            ("es", "La dirección de red ya está en uso para '%{path}'"),
            ("fr", "L’adresse réseau est déjà utilisée pour '%{path}'"),
            (
                "ja",
                "'%{path}' のネットワークアドレスは既に使用されています",
            ),
            ("ko", "'%{path}'의 네트워크 주소가 이미 사용 중입니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_address_not_available",
        HashMap::from([
            ("en", "Network address is not available for '%{path}'"),
            ("zh", "“%{path}”的网络地址不可用"),
            ("de", "Netzwerkadresse für '%{path}' ist nicht verfügbar"),
            (
                "es",
                "La dirección de red no está disponible para '%{path}'",
            ),
            ("fr", "L’adresse réseau n’est pas disponible pour '%{path}'"),
            ("ja", "'%{path}' のネットワークアドレスは利用できません"),
            ("ko", "'%{path}'의 네트워크 주소를 사용할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_network_down",
        HashMap::from([
            ("en", "Network is down while accessing '%{path}'"),
            ("zh", "访问“%{path}”时网络已断开"),
            ("de", "Netzwerk beim Zugriff auf '%{path}' ausgefallen"),
            ("es", "La red está caída al acceder a '%{path}'"),
            ("fr", "Réseau hors service lors de l’accès à '%{path}'"),
            (
                "ja",
                "'%{path}' へのアクセス中にネットワークが停止しています",
            ),
            ("ko", "'%{path}'에 접근하는 동안 네트워크가 중단되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_broken_pipe",
        HashMap::from([
            ("en", "Pipe closed while accessing '%{path}'"),
            ("zh", "访问“%{path}”时管道已关闭"),
            ("de", "Pipe beim Zugriff auf '%{path}' geschlossen"),
            ("es", "La tubería se cerró al acceder a '%{path}'"),
            ("fr", "Tube fermé lors de l’accès à '%{path}'"),
            ("ja", "'%{path}' へのアクセス中にパイプが閉じられました"),
            ("ko", "'%{path}'에 접근하는 동안 파이프가 닫혔습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_already_exists",
        HashMap::from([
            ("en", "File or directory already exists: '%{path}'"),
            ("zh", "文件或目录已存在：“%{path}”"),
            ("de", "Datei oder Verzeichnis existiert bereits: '%{path}'"),
            ("es", "El archivo o directorio ya existe: '%{path}'"),
            ("fr", "Le fichier ou répertoire existe déjà : '%{path}'"),
            (
                "ja",
                "ファイルまたはディレクトリが既に存在します: '%{path}'",
            ),
            ("ko", "파일 또는 디렉터리가 이미 존재합니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_would_block",
        HashMap::from([
            ("en", "File operation would block: '%{path}'"),
            ("zh", "文件操作会阻塞：“%{path}”"),
            ("de", "Dateizugriff würde blockieren: '%{path}'"),
            ("es", "La operación de archivo se bloquearía: '%{path}'"),
            ("fr", "L’opération de fichier serait bloquante : '%{path}'"),
            ("ja", "ファイル操作はブロックされます: '%{path}'"),
            ("ko", "파일 작업이 대기 상태가 됩니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_not_a_directory",
        HashMap::from([
            ("en", "A path component is not a directory: '%{path}'"),
            ("zh", "路径中的某个部分不是目录：“%{path}”"),
            ("de", "Ein Pfadbestandteil ist kein Verzeichnis: '%{path}'"),
            (
                "es",
                "Un componente de la ruta no es un directorio: '%{path}'",
            ),
            (
                "fr",
                "Un composant du chemin n’est pas un répertoire : '%{path}'",
            ),
            ("ja", "パスの一部がディレクトリではありません: '%{path}'"),
            ("ko", "경로의 일부가 디렉터리가 아닙니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_directory_not_empty",
        HashMap::from([
            ("en", "Directory is not empty: '%{path}'"),
            ("zh", "目录不为空：“%{path}”"),
            ("de", "Verzeichnis ist nicht leer: '%{path}'"),
            ("es", "El directorio no está vacío: '%{path}'"),
            ("fr", "Le répertoire n’est pas vide : '%{path}'"),
            ("ja", "ディレクトリが空ではありません: '%{path}'"),
            ("ko", "디렉터리가 비어 있지 않습니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_read_only_filesystem",
        HashMap::from([
            ("en", "Cannot modify '%{path}': the filesystem is read-only"),
            ("zh", "无法修改“%{path}”：文件系统为只读"),
            (
                "de",
                "'%{path}' kann nicht geändert werden: Das Dateisystem ist schreibgeschützt",
            ),
            (
                "es",
                "No se puede modificar '%{path}': el sistema de archivos es de solo lectura",
            ),
            (
                "fr",
                "Impossible de modifier '%{path}' : le système de fichiers est en lecture seule",
            ),
            (
                "ja",
                "'%{path}' を変更できません: ファイルシステムは読み取り専用です",
            ),
            (
                "ko",
                "'%{path}'을(를) 수정할 수 없습니다: 파일 시스템이 읽기 전용입니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_stale_network_file_handle",
        HashMap::from([
            ("en", "Network file handle is no longer valid: '%{path}'"),
            ("zh", "网络文件句柄已失效：“%{path}”"),
            (
                "de",
                "Netzwerk-Dateihandle ist nicht mehr gültig: '%{path}'",
            ),
            (
                "es",
                "El identificador de archivo de red ya no es válido: '%{path}'",
            ),
            (
                "fr",
                "Le descripteur de fichier réseau n’est plus valide : '%{path}'",
            ),
            (
                "ja",
                "ネットワークファイルのハンドルが無効になっています: '%{path}'",
            ),
            (
                "ko",
                "네트워크 파일 핸들이 더 이상 유효하지 않습니다: '%{path}'",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_path_not_absolute",
        HashMap::from([
            ("en", "Path must be absolute: '%{path}'"),
            ("zh", "路径必须是绝对路径：“%{path}”"),
            ("de", "Pfad muss absolut sein: '%{path}'"),
            ("es", "La ruta debe ser absoluta: '%{path}'"),
            ("fr", "Le chemin doit être absolu : '%{path}'"),
            ("ja", "パスは絶対パスである必要があります: '%{path}'"),
            ("ko", "경로는 절대 경로여야 합니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_invalid_input",
        HashMap::from([
            ("en", "Invalid path or file operation argument: '%{path}'"),
            ("zh", "路径或文件操作参数无效：“%{path}”"),
            (
                "de",
                "Ungültiger Pfad oder ungültiges Argument für den Dateizugriff: '%{path}'",
            ),
            (
                "es",
                "Ruta o argumento de operación de archivo no válido: '%{path}'",
            ),
            (
                "fr",
                "Chemin ou argument d’opération de fichier non valide : '%{path}'",
            ),
            ("ja", "パスまたはファイル操作の引数が無効です: '%{path}'"),
            ("ko", "경로 또는 파일 작업 인수가 잘못되었습니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_invalid_data",
        HashMap::from([
            ("en", "Invalid file data: '%{path}'"),
            ("zh", "文件数据无效：“%{path}”"),
            ("de", "Ungültige Dateidaten: '%{path}'"),
            ("es", "Datos de archivo no válidos: '%{path}'"),
            ("fr", "Données de fichier non valides : '%{path}'"),
            ("ja", "ファイルのデータが無効です: '%{path}'"),
            ("ko", "파일 데이터가 잘못되었습니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_timed_out",
        HashMap::from([
            ("en", "File operation timed out: '%{path}'"),
            ("zh", "文件操作超时：“%{path}”"),
            ("de", "Zeitüberschreitung beim Dateizugriff: '%{path}'"),
            (
                "es",
                "Se agotó el tiempo de la operación de archivo: '%{path}'",
            ),
            (
                "fr",
                "Le délai de l’opération de fichier a expiré : '%{path}'",
            ),
            ("ja", "ファイル操作がタイムアウトしました: '%{path}'"),
            ("ko", "파일 작업 시간이 초과되었습니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_write_zero",
        HashMap::from([
            ("en", "Could not write all data to '%{path}'"),
            ("zh", "无法将所有数据写入“%{path}”"),
            (
                "de",
                "Nicht alle Daten konnten nach '%{path}' geschrieben werden",
            ),
            ("es", "No se pudieron escribir todos los datos en '%{path}'"),
            (
                "fr",
                "Impossible d’écrire toutes les données dans '%{path}'",
            ),
            ("ja", "'%{path}' にすべてのデータを書き込めませんでした"),
            ("ko", "'%{path}'에 모든 데이터를 쓸 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_storage_full",
        HashMap::from([
            ("en", "Cannot write to '%{path}': storage is full"),
            ("zh", "无法写入“%{path}”：存储空间已满"),
            (
                "de",
                "'%{path}' kann nicht geschrieben werden: Der Speicher ist voll",
            ),
            (
                "es",
                "No se puede escribir en '%{path}': el almacenamiento está lleno",
            ),
            (
                "fr",
                "Impossible d’écrire dans '%{path}' : l’espace de stockage est plein",
            ),
            ("ja", "'%{path}' に書き込めません: ストレージがいっぱいです"),
            (
                "ko",
                "'%{path}'에 쓸 수 없습니다: 저장 공간이 가득 찼습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_not_seekable",
        HashMap::from([
            ("en", "Cannot seek within '%{path}'"),
            ("zh", "无法在“%{path}”中定位"),
            (
                "de",
                "Positionierung innerhalb von '%{path}' ist nicht möglich",
            ),
            ("es", "No se puede cambiar la posición dentro de '%{path}'"),
            ("fr", "Impossible de se déplacer dans '%{path}'"),
            ("ja", "'%{path}' 内でシークできません"),
            ("ko", "'%{path}' 내에서 위치를 이동할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_quota_exceeded",
        HashMap::from([
            ("en", "Resource quota exceeded for '%{path}'"),
            ("zh", "“%{path}”的资源配额已超出"),
            ("de", "Ressourcenkontingent für '%{path}' überschritten"),
            ("es", "Se superó la cuota de recursos para '%{path}'"),
            ("fr", "Quota de ressources dépassé pour '%{path}'"),
            ("ja", "'%{path}' のリソース使用量が割り当てを超えています"),
            ("ko", "'%{path}'의 리소스 할당량을 초과했습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_file_too_large",
        HashMap::from([
            ("en", "File exceeds the supported size limit: '%{path}'"),
            ("zh", "文件超出支持的大小限制：“%{path}”"),
            (
                "de",
                "Die Datei überschreitet die unterstützte Größenbegrenzung: '%{path}'",
            ),
            (
                "es",
                "El archivo supera el límite de tamaño admitido: '%{path}'",
            ),
            (
                "fr",
                "Le fichier dépasse la taille maximale prise en charge : '%{path}'",
            ),
            (
                "ja",
                "ファイルがサポートされるサイズ制限を超えています: '%{path}'",
            ),
            ("ko", "파일이 지원되는 크기 제한을 초과합니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_resource_busy",
        HashMap::from([
            ("en", "File or resource is busy: '%{path}'"),
            ("zh", "文件或资源正忙：“%{path}”"),
            ("de", "Datei oder Ressource ist belegt: '%{path}'"),
            ("es", "El archivo o recurso está ocupado: '%{path}'"),
            ("fr", "Le fichier ou la ressource est occupé : '%{path}'"),
            ("ja", "ファイルまたはリソースが使用中です: '%{path}'"),
            ("ko", "파일 또는 리소스가 사용 중입니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_executable_file_busy",
        HashMap::from([
            (
                "en",
                "Cannot modify an executable that is running: '%{path}'",
            ),
            ("zh", "无法修改正在运行的可执行文件：“%{path}”"),
            (
                "de",
                "Eine laufende ausführbare Datei kann nicht geändert werden: '%{path}'",
            ),
            (
                "es",
                "No se puede modificar un ejecutable en ejecución: '%{path}'",
            ),
            (
                "fr",
                "Impossible de modifier un exécutable en cours d’exécution : '%{path}'",
            ),
            ("ja", "実行中の実行可能ファイルは変更できません: '%{path}'"),
            ("ko", "실행 중인 실행 파일을 수정할 수 없습니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_deadlock",
        HashMap::from([
            ("en", "File locking would cause a deadlock: '%{path}'"),
            ("zh", "文件锁定会导致死锁：“%{path}”"),
            (
                "de",
                "Die Dateisperre würde eine Verklemmung verursachen: '%{path}'",
            ),
            (
                "es",
                "El bloqueo del archivo causaría un interbloqueo: '%{path}'",
            ),
            (
                "fr",
                "Le verrouillage du fichier provoquerait un interblocage : '%{path}'",
            ),
            (
                "ja",
                "ファイルのロックによりデッドロックが発生します: '%{path}'",
            ),
            ("ko", "파일 잠금으로 인해 교착 상태가 발생합니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_crosses_devices",
        HashMap::from([
            ("en", "Operation crosses devices or filesystems: '%{path}'"),
            ("zh", "操作跨越设备或文件系统：“%{path}”"),
            (
                "de",
                "Der Vorgang überschreitet Geräte- oder Dateisystemgrenzen: '%{path}'",
            ),
            (
                "es",
                "La operación cruza dispositivos o sistemas de archivos: '%{path}'",
            ),
            (
                "fr",
                "L’opération traverse plusieurs périphériques ou systèmes de fichiers : '%{path}'",
            ),
            (
                "ja",
                "操作がデバイスまたはファイルシステムの境界を越えています: '%{path}'",
            ),
            (
                "ko",
                "작업이 장치 또는 파일 시스템 경계를 넘습니다: '%{path}'",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_too_many_links",
        HashMap::from([
            ("en", "Too many hard links to '%{path}'"),
            ("zh", "指向“%{path}”的硬链接过多"),
            ("de", "Zu viele Hardlinks auf '%{path}'"),
            ("es", "Demasiados enlaces físicos a '%{path}'"),
            ("fr", "Trop de liens physiques vers '%{path}'"),
            ("ja", "'%{path}' へのハードリンクが多すぎます"),
            ("ko", "'%{path}'에 대한 하드 링크가 너무 많습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_invalid_filename",
        HashMap::from([
            ("en", "Filename is invalid or too long: '%{path}'"),
            ("zh", "文件名无效或过长：“%{path}”"),
            ("de", "Dateiname ist ungültig oder zu lang: '%{path}'"),
            (
                "es",
                "El nombre de archivo no es válido o es demasiado largo: '%{path}'",
            ),
            (
                "fr",
                "Le nom de fichier est non valide ou trop long : '%{path}'",
            ),
            ("ja", "ファイル名が無効または長すぎます: '%{path}'"),
            ("ko", "파일 이름이 잘못되었거나 너무 깁니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_argument_list_too_long",
        HashMap::from([
            ("en", "Program argument list is too long for '%{path}'"),
            ("zh", "“%{path}”的程序参数列表过长"),
            (
                "de",
                "Die Liste der Programmargumente für '%{path}' ist zu lang",
            ),
            (
                "es",
                "La lista de argumentos del programa es demasiado larga para '%{path}'",
            ),
            (
                "fr",
                "La liste des arguments du programme est trop longue pour '%{path}'",
            ),
            ("ja", "'%{path}' のプログラム引数リストが長すぎます"),
            ("ko", "'%{path}'의 프로그램 인수 목록이 너무 깁니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_interrupted",
        HashMap::from([
            ("en", "File operation was interrupted: '%{path}'"),
            ("zh", "文件操作被中断：“%{path}”"),
            ("de", "Dateizugriff wurde unterbrochen: '%{path}'"),
            ("es", "Se interrumpió la operación de archivo: '%{path}'"),
            ("fr", "L’opération de fichier a été interrompue : '%{path}'"),
            ("ja", "ファイル操作が中断されました: '%{path}'"),
            ("ko", "파일 작업이 중단되었습니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_unsupported",
        HashMap::from([
            ("en", "File operation is not supported: '%{path}'"),
            ("zh", "不支持此文件操作：“%{path}”"),
            ("de", "Dateizugriff wird nicht unterstützt: '%{path}'"),
            ("es", "La operación de archivo no se admite: '%{path}'"),
            (
                "fr",
                "L’opération de fichier n’est pas prise en charge : '%{path}'",
            ),
            ("ja", "ファイル操作はサポートされていません: '%{path}'"),
            ("ko", "지원되지 않는 파일 작업입니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_unexpected_eof",
        HashMap::from([
            ("en", "Unexpected end of file: '%{path}'"),
            ("zh", "文件意外结束：“%{path}”"),
            ("de", "Unerwartetes Dateiende: '%{path}'"),
            ("es", "Fin de archivo inesperado: '%{path}'"),
            ("fr", "Fin de fichier inattendue : '%{path}'"),
            ("ja", "予期しないファイルの終端です: '%{path}'"),
            ("ko", "예기치 않은 파일 끝입니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_out_of_memory",
        HashMap::from([
            ("en", "Not enough memory for file operation: '%{path}'"),
            ("zh", "内存不足，无法执行文件操作：“%{path}”"),
            (
                "de",
                "Nicht genügend Arbeitsspeicher für den Dateizugriff: '%{path}'",
            ),
            (
                "es",
                "No hay suficiente memoria para la operación de archivo: '%{path}'",
            ),
            (
                "fr",
                "Mémoire insuffisante pour l’opération de fichier : '%{path}'",
            ),
            (
                "ja",
                "ファイル操作に必要なメモリが不足しています: '%{path}'",
            ),
            ("ko", "파일 작업을 위한 메모리가 부족합니다: '%{path}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_io_other",
        HashMap::from([
            ("en", "Other file I/O error for '%{path}'"),
            ("zh", "文件“%{path}”发生其他输入/输出错误"),
            ("de", "Sonstiger Datei-E/A-Fehler bei '%{path}'"),
            ("es", "Otro error de E/S en el archivo '%{path}'"),
            ("fr", "Autre erreur d’entrée/sortie du fichier '%{path}'"),
            ("ja", "ファイル '%{path}' のその他の入出力エラー"),
            ("ko", "파일 '%{path}'의 기타 입출력 오류"),
        ]),
    );
    translation_map.set_translation_key(
        "files_json_syntax",
        HashMap::from([
            (
                "en",
                "'%{path}': Invalid JSON syntax at line %{line}, column %{column}",
            ),
            (
                "zh",
                "“%{path}”：第 %{line} 行第 %{column} 列的 JSON 语法无效",
            ),
            (
                "de",
                "'%{path}': Ungültige JSON-Syntax in Zeile %{line}, Spalte %{column}",
            ),
            (
                "es",
                "'%{path}': Sintaxis JSON no válida en la línea %{line}, columna %{column}",
            ),
            (
                "fr",
                "'%{path}' : Syntaxe JSON non valide à la ligne %{line}, colonne %{column}",
            ),
            (
                "ja",
                "'%{path}': %{line} 行 %{column} 列の JSON 構文が無効です",
            ),
            (
                "ko",
                "'%{path}': %{line}행 %{column}열의 JSON 구문이 잘못되었습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_json_unexpected_eof",
        HashMap::from([
            ("en", "'%{path}': Unexpected end of JSON data at line %{line}, column %{column}"),
            ("zh", "“%{path}”：JSON 数据在第 %{line} 行第 %{column} 列意外结束"),
            ("de", "'%{path}': Unerwartetes Ende der JSON-Daten in Zeile %{line}, Spalte %{column}"),
            ("es", "'%{path}': Fin inesperado de los datos JSON en la línea %{line}, columna %{column}"),
            ("fr", "'%{path}' : Fin inattendue des données JSON à la ligne %{line}, colonne %{column}"),
            ("ja", "'%{path}': %{line} 行 %{column} 列で JSON データが予期せず終了しました"),
            ("ko", "'%{path}': %{line}행 %{column}열에서 JSON 데이터가 예기치 않게 끝났습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_json_data",
        HashMap::from([
            ("en", "'%{path}': JSON data does not match the expected structure at line %{line}, column %{column}"),
            ("zh", "“%{path}”：第 %{line} 行第 %{column} 列的 JSON 数据与预期结构不匹配"),
            ("de", "'%{path}': JSON-Daten entsprechen in Zeile %{line}, Spalte %{column} nicht der erwarteten Struktur"),
            ("es", "'%{path}': Los datos JSON no coinciden con la estructura esperada en la línea %{line}, columna %{column}"),
            ("fr", "'%{path}' : Les données JSON ne correspondent pas à la structure attendue à la ligne %{line}, colonne %{column}"),
            ("ja", "'%{path}': %{line} 行 %{column} 列の JSON データが期待される構造と一致しません"),
            ("ko", "'%{path}': %{line}행 %{column}열의 JSON 데이터가 예상 구조와 일치하지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_json_serialization",
        HashMap::from([
            ("en", "'%{path}': Data could not be serialized as JSON"),
            ("zh", "“%{path}”：数据无法序列化为 JSON"),
            (
                "de",
                "'%{path}': Daten konnten nicht als JSON serialisiert werden",
            ),
            (
                "es",
                "'%{path}': No se pudieron serializar los datos como JSON",
            ),
            (
                "fr",
                "'%{path}' : Les données n’ont pas pu être sérialisées en JSON",
            ),
            (
                "ja",
                "'%{path}': データを JSON にシリアライズできませんでした",
            ),
            ("ko", "'%{path}': 데이터를 JSON으로 직렬화할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_toml_parse",
        HashMap::from([
            ("en", "'%{path}': Invalid TOML syntax or data structure"),
            ("zh", "“%{path}”：TOML 语法或数据结构无效"),
            ("de", "'%{path}': Ungültige TOML-Syntax oder Datenstruktur"),
            (
                "es",
                "'%{path}': Sintaxis TOML o estructura de datos no válida",
            ),
            (
                "fr",
                "'%{path}' : Syntaxe TOML ou structure de données non valide",
            ),
            ("ja", "'%{path}': TOML 構文またはデータ構造が無効です"),
            (
                "ko",
                "'%{path}': TOML 구문 또는 데이터 구조가 잘못되었습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_toml_serialization",
        HashMap::from([
            ("en", "'%{path}': Data could not be serialized as TOML"),
            ("zh", "“%{path}”：数据无法序列化为 TOML"),
            (
                "de",
                "'%{path}': Daten konnten nicht als TOML serialisiert werden",
            ),
            (
                "es",
                "'%{path}': No se pudieron serializar los datos como TOML",
            ),
            (
                "fr",
                "'%{path}' : Les données n’ont pas pu être sérialisées en TOML",
            ),
            (
                "ja",
                "'%{path}': データを TOML にシリアライズできませんでした",
            ),
            ("ko", "'%{path}': 데이터를 TOML로 직렬화할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_invalid_utf8",
        HashMap::from([
            ("en", "'%{path}': Invalid UTF-8 at byte %{position} (invalid sequence length: %{length})"),
            ("zh", "“%{path}”：字节 %{position} 处包含无效的 UTF-8（无效序列长度：%{length}）"),
            ("de", "'%{path}': Ungültiges UTF-8 bei Byte %{position} (Länge der ungültigen Sequenz: %{length})"),
            ("es", "'%{path}': UTF-8 no válido en el byte %{position} (longitud de la secuencia no válida: %{length})"),
            ("fr", "'%{path}' : UTF-8 invalide à l’octet %{position} (longueur de la séquence invalide : %{length})"),
            ("ja", "'%{path}': バイト位置 %{position} に無効な UTF-8 があります（無効なシーケンスの長さ: %{length}）"),
            ("ko", "'%{path}': 바이트 %{position}에 잘못된 UTF-8이 있습니다(잘못된 시퀀스 길이: %{length})"),
        ]),
    );
    translation_map.set_translation_key(
        "files_incomplete_utf8",
        HashMap::from([
            (
                "en",
                "'%{path}': Incomplete UTF-8 sequence at byte %{position}",
            ),
            (
                "zh",
                "“%{path}”：字节 %{position} 处包含不完整的 UTF-8 序列",
            ),
            (
                "de",
                "'%{path}': Unvollständige UTF-8-Sequenz bei Byte %{position}",
            ),
            (
                "es",
                "'%{path}': Secuencia UTF-8 incompleta en el byte %{position}",
            ),
            (
                "fr",
                "'%{path}' : Séquence UTF-8 incomplète à l’octet %{position}",
            ),
            (
                "ja",
                "'%{path}': バイト位置 %{position} に不完全な UTF-8 シーケンスがあります",
            ),
            (
                "ko",
                "'%{path}': 바이트 %{position}에 불완전한 UTF-8 시퀀스가 있습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_component_id",
        HashMap::from([
            ("en", "Duplicate component ID '%{key}'"),
            ("zh", "组件 ID“%{key}”重复"),
            ("de", "Doppelte Komponenten-ID '%{key}'"),
            ("es", "ID de componente duplicado '%{key}'"),
            ("fr", "Identifiant de composant en double '%{key}'"),
            ("ja", "コンポーネント ID '%{key}' が重複しています"),
            ("ko", "구성 요소 ID '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_document_id",
        HashMap::from([
            ("en", "Duplicate document object ID '%{key}'"),
            ("zh", "文档对象 ID“%{key}”重复"),
            ("de", "Doppelte Dokumentobjekt-ID '%{key}'"),
            ("es", "ID de objeto del documento duplicado '%{key}'"),
            ("fr", "Identifiant d’objet du document en double '%{key}'"),
            (
                "ja",
                "ドキュメント内のオブジェクト ID '%{key}' が重複しています",
            ),
            ("ko", "문서 객체 ID '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_parameter_key",
        HashMap::from([
            ("en", "Duplicate parameter key '%{key}'"),
            ("zh", "参数键“%{key}”重复"),
            ("de", "Doppelter Parameterschlüssel '%{key}'"),
            ("es", "Clave de parámetro duplicada '%{key}'"),
            ("fr", "Clé de paramètre en double '%{key}'"),
            ("ja", "パラメーターキー '%{key}' が重複しています"),
            ("ko", "매개변수 키 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_global_key",
        HashMap::from([
            ("en", "Duplicate global key '%{key}'"),
            ("zh", "全局键“%{key}”重复"),
            ("de", "Doppelter globaler Schlüssel '%{key}'"),
            ("es", "Clave global duplicada '%{key}'"),
            ("fr", "Clé globale en double '%{key}'"),
            ("ja", "グローバルキー '%{key}' が重複しています"),
            ("ko", "전역 키 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_variable_key",
        HashMap::from([
            ("en", "Duplicate variable key '%{key}'"),
            ("zh", "变量键“%{key}”重复"),
            ("de", "Doppelter Variablenschlüssel '%{key}'"),
            ("es", "Clave de variable duplicada '%{key}'"),
            ("fr", "Clé de variable en double '%{key}'"),
            ("ja", "変数キー '%{key}' が重複しています"),
            ("ko", "변수 키 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_column_key",
        HashMap::from([
            ("en", "Duplicate column key '%{key}'"),
            ("zh", "列键“%{key}”重复"),
            ("de", "Doppelter Spaltenschlüssel '%{key}'"),
            ("es", "Clave de columna duplicada '%{key}'"),
            ("fr", "Clé de colonne en double '%{key}'"),
            ("ja", "列キー '%{key}' が重複しています"),
            ("ko", "열 키 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_map_item_key",
        HashMap::from([
            ("en", "Duplicate map item key '%{key}'"),
            ("zh", "映射项键“%{key}”重复"),
            ("de", "Doppelter Map-Elementschlüssel '%{key}'"),
            ("es", "Clave de elemento de mapa duplicada '%{key}'"),
            ("fr", "Clé d’élément du dictionnaire en double '%{key}'"),
            ("ja", "マップ項目キー '%{key}' が重複しています"),
            ("ko", "맵 항목 키 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_map_entry_key",
        HashMap::from([
            ("en", "Duplicate map entry key '%{key}'"),
            ("zh", "映射条目键“%{key}”重复"),
            ("de", "Doppelter Map-Eintragsschlüssel '%{key}'"),
            ("es", "Clave de entrada de mapa duplicada '%{key}'"),
            ("fr", "Clé d’entrée du dictionnaire en double '%{key}'"),
            ("ja", "マップエントリキー '%{key}' が重複しています"),
            ("ko", "맵 엔트리 키 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_dependency_key",
        HashMap::from([
            ("en", "Duplicate dependency name '%{key}'"),
            ("zh", "依赖项名称“%{key}”重复"),
            ("de", "Doppelter Abhängigkeitsname '%{key}'"),
            ("es", "Nombre de dependencia duplicado '%{key}'"),
            ("fr", "Nom de dépendance en double '%{key}'"),
            ("ja", "依存関係名 '%{key}' が重複しています"),
            ("ko", "종속성 이름 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_translation_key",
        HashMap::from([
            ("en", "Duplicate translation key '%{key}'"),
            ("zh", "翻译键“%{key}”重复"),
            ("de", "Doppelter Übersetzungsschlüssel '%{key}'"),
            ("es", "Clave de traducción duplicada '%{key}'"),
            ("fr", "Clé de traduction en double '%{key}'"),
            ("ja", "翻訳キー '%{key}' が重複しています"),
            ("ko", "번역 키 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_duplicate_translation_language",
        HashMap::from([
            ("en", "Duplicate translation language '%{key}'"),
            ("zh", "翻译语言“%{key}”重复"),
            ("de", "Doppelte Übersetzungssprache '%{key}'"),
            ("es", "Idioma de traducción duplicado '%{key}'"),
            ("fr", "Langue de traduction en double '%{key}'"),
            ("ja", "翻訳言語 '%{key}' が重複しています"),
            ("ko", "번역 언어 '%{key}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_table_default_row_width",
        HashMap::from([
            ("en", "Table default row %{row} has %{values} values but the table has %{columns} columns"),
            ("zh", "表格默认数据第 %{row} 行有 %{values} 个值，但表格有 %{columns} 列"),
            ("de", "Standardzeile %{row} der Tabelle hat %{values} Werte, die Tabelle hat aber %{columns} Spalten"),
            ("es", "La fila predeterminada %{row} de la tabla tiene %{values} valores, pero la tabla tiene %{columns} columnas"),
            ("fr", "La ligne par défaut %{row} du tableau contient %{values} valeurs, mais le tableau a %{columns} colonnes"),
            ("ja", "テーブルの既定行 %{row} には %{values} 個の値がありますが、テーブルの列数は %{columns} です"),
            ("ko", "테이블 기본 행 %{row}에 값이 %{values}개 있지만 테이블의 열은 %{columns}개입니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_table_unit_count_mismatch",
        HashMap::from([
            ("en", "Table unit count %{units} does not match its column count %{columns}"),
            ("zh", "表格单位数量 %{units} 与列数 %{columns} 不匹配"),
            ("de", "Die Anzahl der Tabelleneinheiten %{units} stimmt nicht mit der Spaltenanzahl %{columns} überein"),
            ("es", "El número de unidades de la tabla, %{units}, no coincide con su número de columnas, %{columns}"),
            ("fr", "Le nombre d’unités du tableau (%{units}) ne correspond pas à son nombre de colonnes (%{columns})"),
            ("ja", "テーブルの単位数 %{units} が列数 %{columns} と一致しません"),
            ("ko", "테이블 단위 수 %{units}이(가) 열 수 %{columns}와(과) 일치하지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_parameter_override_invalid_value",
        HashMap::from([
            ("en", "Invalid override value for parameter '%{key}'"),
            ("zh", "参数“%{key}”的覆盖值无效"),
            (
                "de",
                "Ungültiger Überschreibungswert für Parameter '%{key}'",
            ),
            (
                "es",
                "Valor de anulación no válido para el parámetro '%{key}'",
            ),
            (
                "fr",
                "Valeur de remplacement non valide pour le paramètre '%{key}'",
            ),
            ("ja", "パラメーター '%{key}' の上書き値が無効です"),
            ("ko", "매개변수 '%{key}'의 재정의 값이 잘못되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_parameter_override_unknown",
        HashMap::from([
            (
                "en",
                "Unknown model parameter '%{key}' in parameter override",
            ),
            ("zh", "参数覆盖中存在未知模型参数“%{key}”"),
            (
                "de",
                "Unbekannter Modellparameter '%{key}' in Parameterüberschreibung",
            ),
            (
                "es",
                "Parámetro de modelo desconocido '%{key}' en la anulación de parámetro",
            ),
            (
                "fr",
                "Paramètre de modèle inconnu '%{key}' dans le remplacement de paramètre",
            ),
            (
                "ja",
                "パラメーター上書きに不明なモデルパラメーター '%{key}' があります",
            ),
            (
                "ko",
                "매개변수 재정의에 알 수 없는 모델 매개변수 '%{key}'이(가) 있습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_parameter_override_type_mismatch",
        HashMap::from([
            ("en", "Override value for parameter '%{key}' does not match the model parameter type"),
            ("zh", "参数“%{key}”的覆盖值与模型参数类型不匹配"),
            ("de", "Der Überschreibungswert für Parameter '%{key}' entspricht nicht dem Modellparametertyp"),
            ("es", "El valor de anulación del parámetro '%{key}' no coincide con el tipo de parámetro del modelo"),
            ("fr", "La valeur de remplacement du paramètre '%{key}' ne correspond pas au type du paramètre du modèle"),
            ("ja", "パラメーター '%{key}' の上書き値がモデルパラメーターの型と一致しません"),
            ("ko", "매개변수 '%{key}'의 재정의 값이 모델 매개변수 유형과 일치하지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_invalid_metric_threshold",
        HashMap::from([
            ("en", "Invalid metric threshold '%{metric}' = '%{value}'"),
            ("zh", "指标阈值“%{metric}” = “%{value}”无效"),
            (
                "de",
                "Ungültiger Metrik-Schwellenwert '%{metric}' = '%{value}'",
            ),
            ("es", "Umbral de métrica no válido '%{metric}' = '%{value}'"),
            (
                "fr",
                "Seuil de métrique non valide '%{metric}' = '%{value}'",
            ),
            ("ja", "無効なメトリクスしきい値 '%{metric}' = '%{value}'"),
            ("ko", "잘못된 메트릭 임계값 '%{metric}' = '%{value}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_duplicate_case",
        HashMap::from([
            ("en", "Duplicate test case name '%{case}'"),
            ("zh", "测试用例名称“%{case}”重复"),
            ("de", "Doppelter Testfallname '%{case}'"),
            ("es", "Nombre de caso de prueba duplicado '%{case}'"),
            ("fr", "Nom de cas de test en double '%{case}'"),
            ("ja", "テストケース名 '%{case}' が重複しています"),
            ("ko", "테스트 케이스 이름 '%{case}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_no_active_metrics",
        HashMap::from([
            ("en", "Test case '%{case}' has no active metric thresholds for signal '%{signal}'"),
            ("zh", "测试用例“%{case}”对信号“%{signal}”没有启用的指标阈值"),
            ("de", "Testfall '%{case}' hat keine aktiven Metrik-Schwellenwerte für Signal '%{signal}'"),
            ("es", "El caso de prueba '%{case}' no tiene umbrales de métrica activos para la señal '%{signal}'"),
            ("fr", "Le cas de test '%{case}' n’a aucun seuil de métrique actif pour le signal '%{signal}'"),
            ("ja", "テストケース '%{case}' には信号 '%{signal}' の有効なメトリクスしきい値がありません"),
            ("ko", "테스트 케이스 '%{case}'에 신호 '%{signal}'에 대한 활성 메트릭 임계값이 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_invalid_signal",
        HashMap::from([
            ("en", "Invalid test signal name '%{signal}'"),
            ("zh", "无效的测试信号名称“%{signal}”"),
            ("de", "Ungültiger Testsignalname '%{signal}'"),
            ("es", "Nombre de señal de prueba no válido '%{signal}'"),
            ("fr", "Nom de signal de test non valide '%{signal}'"),
            ("ja", "無効なテスト信号名 '%{signal}'"),
            ("ko", "잘못된 테스트 신호 이름 '%{signal}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_duplicate_signal",
        HashMap::from([
            ("en", "Duplicate test signal '%{signal}'"),
            ("zh", "测试信号“%{signal}”重复"),
            ("de", "Doppeltes Testsignal '%{signal}'"),
            ("es", "Señal de prueba duplicada '%{signal}'"),
            ("fr", "Signal de test en double '%{signal}'"),
            ("ja", "テスト信号 '%{signal}' が重複しています"),
            ("ko", "테스트 신호 '%{signal}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_missing_baseline",
        HashMap::from([
            ("en", "Missing baseline archive '%{path}' (run 'hrafnix test --update' to generate)"),
            ("zh", "缺少基线归档“%{path}”（请运行“hrafnix test --update”生成）"),
            ("de", "Fehlendes Basisarchiv '%{path}' (führen Sie 'hrafnix test --update' zum Erzeugen aus)"),
            ("es", "Falta el archivo de referencia '%{path}' (ejecute 'hrafnix test --update' para generarlo)"),
            ("fr", "Archive de référence manquante '%{path}' (exécutez 'hrafnix test --update' pour la générer)"),
            ("ja", "ベースラインアーカイブ '%{path}' が見つかりません（'hrafnix test --update' で生成してください）"),
            ("ko", "기준선 아카이브 '%{path}'이(가) 없습니다('hrafnix test --update'를 실행하여 생성하세요)"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_unexpected_baseline",
        HashMap::from([
            ("en", "Unexpected baseline archive '%{path}' does not match any configured test case"),
            ("zh", "意外的基线归档“%{path}”不匹配任何已配置的测试用例"),
            ("de", "Unerwartetes Basisarchiv '%{path}' entspricht keinem konfigurierten Testfall"),
            ("es", "El archivo de referencia inesperado '%{path}' no coincide con ningún caso de prueba configurado"),
            ("fr", "L’archive de référence inattendue '%{path}' ne correspond à aucun cas de test configuré"),
            ("ja", "予期しないベースラインアーカイブ '%{path}' はどの設定済みテストケースにも一致しません"),
            ("ko", "예상치 못한 기준선 아카이브 '%{path}'이(가) 설정된 테스트 케이스와 일치하지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_unknown_case",
        HashMap::from([
            ("en", "Test case '%{case}' not found in '%{test}'"),
            ("zh", "在“%{test}”中未找到测试用例“%{case}”"),
            ("de", "Testfall '%{case}' in '%{test}' nicht gefunden"),
            (
                "es",
                "No se encontró el caso de prueba '%{case}' en '%{test}'",
            ),
            ("fr", "Cas de test '%{case}' introuvable dans '%{test}'"),
            ("ja", "テストケース '%{case}' が '%{test}' に見つかりません"),
            (
                "ko",
                "'%{test}'에서 테스트 케이스 '%{case}'을(를) 찾을 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_baseline_read_error",
        HashMap::from([
            ("en", "Failed to read baseline '%{path}': %{error}"),
            ("zh", "读取基线“%{path}”失败：%{error}"),
            (
                "de",
                "Basis '%{path}' konnte nicht gelesen werden: %{error}",
            ),
            ("es", "No se pudo leer la referencia '%{path}': %{error}"),
            (
                "fr",
                "Échec de la lecture de la référence '%{path}' : %{error}",
            ),
            (
                "ja",
                "ベースライン '%{path}' の読み込みに失敗しました: %{error}",
            ),
            ("ko", "기준선 '%{path}'을(를) 읽지 못했습니다: %{error}"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_baseline_empty_time",
        HashMap::from([
            ("en", "Baseline '%{path}' has an empty /time array"),
            ("zh", "基线“%{path}”的 /time 数组为空"),
            ("de", "Basis '%{path}' enthält ein leeres /time-Array"),
            ("es", "La referencia '%{path}' tiene una matriz /time vacía"),
            (
                "fr",
                "La référence '%{path}' contient un tableau /time vide",
            ),
            ("ja", "ベースライン '%{path}' の /time 配列が空です"),
            ("ko", "기준선 '%{path}'의 /time 배열이 비어 있습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_baseline_no_signals",
        HashMap::from([
            ("en", "Baseline '%{path}' contains no recorded signals"),
            ("zh", "基线“%{path}”不包含任何已记录的信号"),
            (
                "de",
                "Basis '%{path}' enthält keine aufgezeichneten Signale",
            ),
            (
                "es",
                "La referencia '%{path}' no contiene señales registradas",
            ),
            (
                "fr",
                "La référence '%{path}' ne contient aucun signal enregistré",
            ),
            ("ja", "ベースライン '%{path}' に記録された信号がありません"),
            ("ko", "기준선 '%{path}'에 기록된 신호가 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_time_grid_mismatch",
        HashMap::from([
            ("en", "Baseline time grid mismatch for '%{case}' (run 'hrafnix test --update' to refresh)"),
            ("zh", "“%{case}”的基线时间网格不匹配（请运行“hrafnix test --update”刷新）"),
            ("de", "Zeitgitter-Abweichung der Basis für '%{case}' (führen Sie 'hrafnix test --update' zum Aktualisieren aus)"),
            ("es", "Desajuste en la malla temporal de referencia para '%{case}' (ejecute 'hrafnix test --update' para actualizar)"),
            ("fr", "Décalage de la grille temporelle de référence pour '%{case}' (exécutez 'hrafnix test --update' pour actualiser)"),
            ("ja", "'%{case}' のベースライン時間グリッドが一致しません（'hrafnix test --update' で更新してください）"),
            ("ko", "'%{case}'의 기준선 시간 그리드가 일치하지 않습니다('hrafnix test --update'로 갱신하세요)"),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_signal_missing",
        HashMap::from([
            ("en", "Signal '%{signal}' was not found in %{source}"),
            ("zh", "在 %{source} 中未找到信号“%{signal}”"),
            ("de", "Signal '%{signal}' wurde in %{source} nicht gefunden"),
            ("es", "No se encontró la señal '%{signal}' en %{source}"),
            ("fr", "Le signal '%{signal}' est introuvable dans %{source}"),
            ("ja", "信号 '%{signal}' が %{source} に見つかりません"),
            (
                "ko",
                "%{source}에서 신호 '%{signal}'을(를) 찾을 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_signal_missing_in_simulation",
        HashMap::from([
            (
                "en",
                "Signal '%{signal}' was not found in simulation output",
            ),
            ("zh", "在模拟输出中未找到信号“%{signal}”"),
            (
                "de",
                "Signal '%{signal}' wurde in der Simulationsausgabe nicht gefunden",
            ),
            (
                "es",
                "No se encontró la señal '%{signal}' en la salida de la simulación",
            ),
            (
                "fr",
                "Le signal '%{signal}' est introuvable dans la sortie de simulation",
            ),
            (
                "ja",
                "信号 '%{signal}' がシミュレーション出力に見つかりません",
            ),
            (
                "ko",
                "시뮬레이션 출력에서 신호 '%{signal}'을(를) 찾을 수 없습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_test_metric_failed",
        HashMap::from([
            ("en", "Signal '%{signal}' failed %{metric}: actual %{actual} (threshold %{threshold})"),
            ("zh", "信号“%{signal}”未通过 %{metric}：实际 %{actual}（阈值 %{threshold}）"),
            ("de", "Signal '%{signal}' hat %{metric} nicht bestanden: tatsächlich %{actual} (Schwellenwert %{threshold})"),
            ("es", "La señal '%{signal}' falló en %{metric}: real %{actual} (umbral %{threshold})"),
            ("fr", "Le signal '%{signal}' a échoué à %{metric} : valeur obtenue %{actual} (seuil %{threshold})"),
            ("ja", "信号 '%{signal}' が %{metric} に不合格でした: 実測 %{actual}（しきい値 %{threshold}）"),
            ("ko", "신호 '%{signal}'이(가) %{metric}에 실패했습니다: 실제 %{actual}(임계값 %{threshold})"),
        ]),
    );
    add_monte_carlo_files_translation_map(translation_map);
}

/// Registers Monte Carlo file-validation and summary-output translations.
fn add_monte_carlo_files_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "files_mc_invalid_samples",
        HashMap::from([
            (
                "en",
                "Monte Carlo sample count must be at least 1, got %{samples}",
            ),
            ("zh", "蒙特卡洛样本数必须至少为 1，实际为 %{samples}"),
            (
                "de",
                "Die Monte-Carlo-Stichprobenanzahl muss mindestens 1 sein, erhalten: %{samples}",
            ),
            (
                "es",
                "El número de muestras de Monte Carlo debe ser al menos 1; se obtuvo %{samples}",
            ),
            (
                "fr",
                "Le nombre d’échantillons Monte Carlo doit être au moins 1, reçu %{samples}",
            ),
            (
                "ja",
                "モンテカルロのサンプル数は 1 以上である必要があります（指定値: %{samples}）",
            ),
            (
                "ko",
                "몬테카를로 샘플 수는 1 이상이어야 합니다(입력값: %{samples})",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "files_mc_empty_distributions",
        HashMap::from([
            ("en", "Monte Carlo specification must define at least one parameter distribution"),
            ("zh", "蒙特卡洛规范必须至少定义一个参数分布"),
            ("de", "Die Monte-Carlo-Spezifikation muss mindestens eine Parameterverteilung definieren"),
            ("es", "La especificación de Monte Carlo debe definir al menos una distribución de parámetro"),
            ("fr", "La spécification Monte Carlo doit définir au moins une distribution de paramètre"),
            ("ja", "モンテカルロ仕様には少なくとも 1 つのパラメーター分布を定義する必要があります"),
            ("ko", "몬테카를로 사양에는 하나 이상의 매개변수 분포를 정의해야 합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_mc_parameter_conflict",
        HashMap::from([
            ("en", "Parameter '%{key}' cannot appear in both [parameters] and [distributions]"),
            ("zh", "参数“%{key}”不能同时出现在 [parameters] 和 [distributions] 中"),
            ("de", "Parameter '%{key}' darf nicht sowohl in [parameters] als auch in [distributions] vorkommen"),
            ("es", "El parámetro '%{key}' no puede aparecer en [parameters] y [distributions] a la vez"),
            ("fr", "Le paramètre '%{key}' ne peut pas figurer à la fois dans [parameters] et [distributions]"),
            ("ja", "パラメーター '%{key}' は [parameters] と [distributions] の両方に指定できません"),
            ("ko", "매개변수 '%{key}'은(는) [parameters]와 [distributions]에 동시에 지정할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_mc_invalid_distribution",
        HashMap::from([
            (
                "en",
                "Invalid Monte Carlo distribution parameters for '%{key}'",
            ),
            ("zh", "“%{key}”的蒙特卡洛分布参数无效"),
            (
                "de",
                "Ungültige Monte-Carlo-Verteilungsparameter für '%{key}'",
            ),
            (
                "es",
                "Parámetros de distribución de Monte Carlo no válidos para '%{key}'",
            ),
            (
                "fr",
                "Paramètres de distribution Monte Carlo non valides pour '%{key}'",
            ),
            ("ja", "'%{key}' のモンテカルロ分布パラメーターが無効です"),
            ("ko", "'%{key}'의 몬테카를로 분포 매개변수가 잘못되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_mc_invalid_signal",
        HashMap::from([
            ("en", "Invalid Monte Carlo signal name '%{signal}'"),
            ("zh", "无效的蒙特卡洛信号名称“%{signal}”"),
            ("de", "Ungültiger Monte-Carlo-Signalname '%{signal}'"),
            ("es", "Nombre de señal de Monte Carlo no válido '%{signal}'"),
            ("fr", "Nom de signal Monte Carlo non valide '%{signal}'"),
            ("ja", "無効なモンテカルロ信号名 '%{signal}'"),
            ("ko", "잘못된 몬테카를로 신호 이름 '%{signal}'"),
        ]),
    );
    translation_map.set_translation_key(
        "files_mc_duplicate_signal",
        HashMap::from([
            ("en", "Duplicate Monte Carlo signal '%{signal}'"),
            ("zh", "蒙特卡洛信号“%{signal}”重复"),
            ("de", "Doppeltes Monte-Carlo-Signal '%{signal}'"),
            ("es", "Señal de Monte Carlo duplicada '%{signal}'"),
            ("fr", "Signal Monte Carlo en double '%{signal}'"),
            ("ja", "モンテカルロ信号 '%{signal}' が重複しています"),
            ("ko", "몬테카를로 신호 '%{signal}'이(가) 중복되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "files_mc_summary_write_error",
        HashMap::from([
            (
                "en",
                "Failed to write Monte Carlo summary '%{path}': %{error}",
            ),
            ("zh", "写入蒙特卡洛摘要“%{path}”失败：%{error}"),
            (
                "de",
                "Monte-Carlo-Zusammenfassung '%{path}' konnte nicht geschrieben werden: %{error}",
            ),
            (
                "es",
                "No se pudo escribir el resumen de Monte Carlo '%{path}': %{error}",
            ),
            (
                "fr",
                "Échec de l’écriture du résumé Monte Carlo '%{path}' : %{error}",
            ),
            (
                "ja",
                "モンテカルロサマリー '%{path}' の書き込みに失敗しました: %{error}",
            ),
            (
                "ko",
                "몬테카를로 요약 '%{path}'을(를) 쓰지 못했습니다: %{error}",
            ),
        ]),
    );
}
