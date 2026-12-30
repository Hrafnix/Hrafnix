use hrafnix_shareable_string::SharedStringTranslationMap;
use std::collections::HashMap;

/// Adds translations for the Hrafnix command-line interface.
pub(crate) fn add_hrafnix_translation_map(translation_map: &mut SharedStringTranslationMap) {
    translation_map.set_translation_key(
        "hrafnix_about",
        HashMap::from([
            (
                "en",
                "Create, check, format, simulate, and test Hrafnix projects.",
            ),
            ("zh", "创建、检查、格式化、模拟和测试 Hrafnix 项目。"),
            (
                "de",
                "Hrafnix-Projekte erstellen, prüfen, formatieren, simulieren und testen.",
            ),
            (
                "es",
                "Cree, compruebe, dé formato, simule y pruebe proyectos de Hrafnix.",
            ),
            (
                "fr",
                "Crée, vérifie, formate, simule et teste des projets Hrafnix.",
            ),
            (
                "ja",
                "Hrafnix プロジェクトを作成、検証、整形、シミュレート、テストします。",
            ),
            (
                "ko",
                "Hrafnix 프로젝트를 생성, 검사, 서식 지정, 시뮬레이션 및 테스트합니다.",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_new",
        HashMap::from([
            ("en", "Creates a new Hrafnix project"),
            ("zh", "创建新的 Hrafnix 项目"),
            ("de", "Erstellt ein neues Hrafnix-Projekt"),
            ("es", "Crea un nuevo proyecto de Hrafnix"),
            ("fr", "Crée un nouveau projet Hrafnix"),
            ("ja", "新しい Hrafnix プロジェクトを作成します"),
            ("ko", "새 Hrafnix 프로젝트를 생성합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_new_created",
        HashMap::from([
            ("en", "Created Hrafnix project '%{name}' at '%{path}'"),
            ("zh", "已在“%{path}”创建 Hrafnix 项目“%{name}”"),
            ("de", "Hrafnix-Projekt „%{name}“ unter „%{path}“ erstellt"),
            ("es", "Proyecto de Hrafnix «%{name}» creado en «%{path}»"),
            ("fr", "Projet Hrafnix « %{name} » créé dans « %{path} »"),
            (
                "ja",
                "Hrafnix プロジェクト「%{name}」を「%{path}」に作成しました",
            ),
            (
                "ko",
                "'%{path}'에 Hrafnix 프로젝트 '%{name}'을(를) 생성했습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_new_path",
        HashMap::from([
            ("en", "Path where the new Hrafnix project will be created"),
            ("zh", "创建新 Hrafnix 项目的路径"),
            (
                "de",
                "Pfad, unter dem das neue Hrafnix-Projekt erstellt wird",
            ),
            ("es", "Ruta donde se creará el nuevo proyecto de Hrafnix"),
            ("fr", "Chemin où le nouveau projet Hrafnix sera créé"),
            ("ja", "新しい Hrafnix プロジェクトを作成するパス"),
            ("ko", "새 Hrafnix 프로젝트를 생성할 경로"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_new_name",
        HashMap::from([
            (
                "en",
                "Package name for the project (defaults to the directory name)",
            ),
            ("zh", "项目的包名（默认为目录名）"),
            (
                "de",
                "Paketname für das Projekt (Standard: Verzeichnisname)",
            ),
            (
                "es",
                "Nombre del paquete del proyecto (predeterminado: nombre del directorio)",
            ),
            (
                "fr",
                "Nom du paquet du projet (par défaut : nom du répertoire)",
            ),
            ("ja", "プロジェクトのパッケージ名（既定: ディレクトリ名）"),
            ("ko", "프로젝트의 패키지 이름(기본값: 디렉터리 이름)"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_check",
        HashMap::from([
            (
                "en",
                "Checks models, tests, and baselines in a Hrafnix project",
            ),
            ("zh", "检查 Hrafnix 项目中的模型、测试和基线"),
            (
                "de",
                "Prüft Modelle, Tests und Basisdaten in einem Hrafnix-Projekt",
            ),
            (
                "es",
                "Comprueba los modelos, las pruebas y las referencias de un proyecto de Hrafnix",
            ),
            (
                "fr",
                "Vérifie les modèles, les tests et les références d’un projet Hrafnix",
            ),
            (
                "ja",
                "Hrafnix プロジェクト内のモデル、テスト、ベースラインを検証します",
            ),
            (
                "ko",
                "Hrafnix 프로젝트의 모델, 테스트 및 기준선을 검사합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_check_path",
        HashMap::from([
            (
                "en",
                "Path to the Hrafnix project directory (defaults to the current directory)",
            ),
            ("zh", "Hrafnix 项目目录的路径（默认为当前目录）"),
            (
                "de",
                "Pfad zum Hrafnix-Projektverzeichnis (Standard: aktuelles Verzeichnis)",
            ),
            (
                "es",
                "Ruta al directorio del proyecto de Hrafnix (predeterminada: directorio actual)",
            ),
            (
                "fr",
                "Chemin vers le répertoire du projet Hrafnix (par défaut : répertoire courant)",
            ),
            (
                "ja",
                "Hrafnix プロジェクトディレクトリへのパス（既定: 現在のディレクトリ）",
            ),
            (
                "ko",
                "Hrafnix 프로젝트 디렉터리 경로(기본값: 현재 디렉터리)",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_format",
        HashMap::from([
            ("en", "Formats a Hrafnix project"),
            ("zh", "格式化 Hrafnix 项目"),
            ("de", "Formatiert ein Hrafnix-Projekt"),
            ("es", "Da formato a un proyecto de Hrafnix"),
            ("fr", "Formate un projet Hrafnix"),
            ("ja", "Hrafnix プロジェクトを整形します"),
            ("ko", "Hrafnix 프로젝트의 서식을 지정합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate",
        HashMap::from([
            ("en", "Simulates a model in a Hrafnix project"),
            ("zh", "模拟 Hrafnix 项目中的模型"),
            ("de", "Simuliert ein Modell in einem Hrafnix-Projekt"),
            ("es", "Simula un modelo en un proyecto de Hrafnix"),
            ("fr", "Simule un modèle dans un projet Hrafnix"),
            ("ja", "Hrafnix プロジェクト内のモデルをシミュレートします"),
            ("ko", "Hrafnix 프로젝트의 모델을 시뮬레이션합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_path",
        HashMap::from([
            (
                "en",
                "Path to the Hrafnix project directory (defaults to the current directory)",
            ),
            ("zh", "Hrafnix 项目目录的路径（默认为当前目录）"),
            (
                "de",
                "Pfad zum Hrafnix-Projektverzeichnis (Standard: aktuelles Verzeichnis)",
            ),
            (
                "es",
                "Ruta al directorio del proyecto de Hrafnix (predeterminada: directorio actual)",
            ),
            (
                "fr",
                "Chemin vers le répertoire du projet Hrafnix (par défaut : répertoire courant)",
            ),
            (
                "ja",
                "Hrafnix プロジェクトディレクトリへのパス（既定: 現在のディレクトリ）",
            ),
            (
                "ko",
                "Hrafnix 프로젝트 디렉터리 경로(기본값: 현재 디렉터리)",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_model",
        HashMap::from([
            ("en", "Model filename under models/ to simulate"),
            ("zh", "要模拟的 models/ 下的模型文件名"),
            ("de", "Modelldateiname unter models/ zur Simulation"),
            ("es", "Nombre del archivo de modelo en models/ a simular"),
            ("fr", "Nom du fichier de modèle sous models/ à simuler"),
            ("ja", "シミュレートする models/ 配下のモデルファイル名"),
            ("ko", "시뮬레이션할 models/ 아래의 모델 파일 이름"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_print_result_path",
        HashMap::from([
            ("en", "Print only the result path"),
            ("zh", "仅输出结果路径"),
            ("de", "Nur den Ergebnispfad ausgeben"),
            ("es", "Mostrar solo la ruta del resultado"),
            ("fr", "Afficher uniquement le chemin du résultat"),
            ("ja", "結果のパスのみを表示する"),
            ("ko", "결과 경로만 출력"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_interrupt_handler_failed",
        HashMap::from([
            ("en", "Could not set up Ctrl+C handling for simulation"),
            ("zh", "无法为模拟设置 Ctrl+C 处理"),
            (
                "de",
                "Die Verarbeitung von Strg+C konnte für die Simulation nicht eingerichtet werden",
            ),
            (
                "es",
                "No se pudo configurar el manejo de Ctrl+C para la simulación",
            ),
            (
                "fr",
                "Impossible de configurer la gestion de Ctrl+C pour la simulation",
            ),
            ("ja", "シミュレーションの Ctrl+C 処理を設定できませんでした"),
            ("ko", "시뮬레이션의 Ctrl+C 처리를 설정하지 못했습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_result_path_line_break",
        HashMap::from([
            ("en", "--print-result-path does not support project paths containing line breaks"),
            ("zh", "--print-result-path 不支持包含换行符的项目路径"),
            ("de", "--print-result-path unterstützt keine Projektpfade mit Zeilenumbrüchen"),
            ("es", "--print-result-path no admite rutas de proyecto que contengan saltos de línea"),
            ("fr", "--print-result-path ne prend pas en charge les chemins de projet contenant des sauts de ligne"),
            ("ja", "--print-result-path は改行を含むプロジェクトのパスに対応していません"),
            ("ko", "--print-result-path는 줄 바꿈이 포함된 프로젝트 경로를 지원하지 않습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_single_file",
        HashMap::from([
            (
                "en",
                "Write results as a single-file .hxrc container instead of a .hxr folder",
            ),
            (
                "zh",
                "将结果写入单文件 .hxrc 容器，而不是 .hxr 文件夹",
            ),
            (
                "de",
                "Ergebnisse als einzelnen .hxrc-Container statt eines .hxr-Ordners schreiben",
            ),
            (
                "es",
                "Escribir los resultados como un contenedor .hxrc de un solo archivo en lugar de una carpeta .hxr",
            ),
            (
                "fr",
                "Écrire les résultats dans un conteneur monofichier .hxrc au lieu d’un dossier .hxr",
            ),
            (
                "ja",
                ".hxr フォルダーではなく単一の .hxrc コンテナーとして結果を書き出す",
            ),
            (
                "ko",
                ".hxr 폴더 대신 단일 .hxrc 컨테이너 파일로 결과를 저장",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_threads",
        HashMap::from([
            (
                "en",
                "Worker threads for parallel TLM C/Q phases (0 = auto)",
            ),
            ("zh", "用于并行 TLM C/Q 阶段的工作线程数（0 = 自动）"),
            (
                "de",
                "Worker-Threads für parallele TLM-C/Q-Phasen (0 = automatisch)",
            ),
            (
                "es",
                "Hilos de trabajo para fases TLM C/Q paralelas (0 = automático)",
            ),
            (
                "fr",
                "Threads de travail pour les phases TLM C/Q parallèles (0 = auto)",
            ),
            (
                "ja",
                "並列 TLM C/Q フェーズ用のワーカースレッド数（0 = 自動）",
            ),
            ("ko", "병렬 TLM C/Q 단계를 위한 작업자 스레드 수(0 = 자동)"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_simulate_completed",
        HashMap::from([
            ("en", "Simulated '%{model}' (%{steps} steps) -> '%{output}'"),
            ("zh", "已模拟“%{model}”（%{steps} 步）->“%{output}”"),
            (
                "de",
                "„%{model}“ simuliert (%{steps} Schritte) -> „%{output}“",
            ),
            ("es", "Se simuló «%{model}» (%{steps} pasos) -> «%{output}»"),
            ("fr", "« %{model} » simulé (%{steps} pas) -> « %{output} »"),
            (
                "ja",
                "「%{model}」をシミュレートしました（%{steps} ステップ）->「%{output}」",
            ),
            (
                "ko",
                "'%{model}' 시뮬레이션 완료(%{steps}단계) -> '%{output}'",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_usage",
        HashMap::from([
            ("en", "Usage:"),
            ("zh", "用法："),
            ("de", "Verwendung:"),
            ("es", "Uso:"),
            ("fr", "Utilisation :"),
            ("ja", "使用法:"),
            ("ko", "사용법:"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_commands",
        HashMap::from([
            ("en", "Commands"),
            ("zh", "命令"),
            ("de", "Befehle"),
            ("es", "Comandos"),
            ("fr", "Commandes"),
            ("ja", "コマンド"),
            ("ko", "명령"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_options",
        HashMap::from([
            ("en", "Options"),
            ("zh", "选项"),
            ("de", "Optionen"),
            ("es", "Opciones"),
            ("fr", "Options"),
            ("ja", "オプション"),
            ("ko", "옵션"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_arguments",
        HashMap::from([
            ("en", "Arguments"),
            ("zh", "参数"),
            ("de", "Argumente"),
            ("es", "Argumentos"),
            ("fr", "Arguments"),
            ("ja", "引数"),
            ("ko", "인수"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_help",
        HashMap::from([
            ("en", "Print help (see a summary with '-h')"),
            ("zh", "显示帮助（使用 '-h' 查看摘要）"),
            ("de", "Hilfe anzeigen (Zusammenfassung mit '-h')"),
            ("es", "Muestra la ayuda (consulte un resumen con '-h')"),
            ("fr", "Affiche l’aide (voir le résumé avec '-h')"),
            ("ja", "ヘルプを表示します（概要は '-h' で表示）"),
            ("ko", "도움말을 표시합니다('-h'로 요약 보기)"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_version",
        HashMap::from([
            ("en", "Print version"),
            ("zh", "显示版本"),
            ("de", "Version anzeigen"),
            ("es", "Muestra la versión"),
            ("fr", "Affiche la version"),
            ("ja", "バージョンを表示します"),
            ("ko", "버전을 표시합니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_debug",
        HashMap::from([
            ("en", "debug"),
            ("zh", "调试"),
            ("de", "Debug"),
            ("es", "depuración"),
            ("fr", "débogage"),
            ("ja", "デバッグ"),
            ("ko", "디버그"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_info",
        HashMap::from([
            ("en", "info"),
            ("zh", "信息"),
            ("de", "Info"),
            ("es", "información"),
            ("fr", "info"),
            ("ja", "情報"),
            ("ko", "정보"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_warning",
        HashMap::from([
            ("en", "warning"),
            ("zh", "警告"),
            ("de", "Warnung"),
            ("es", "advertencia"),
            ("fr", "avertissement"),
            ("ja", "警告"),
            ("ko", "경고"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error",
        HashMap::from([
            ("en", "error"),
            ("zh", "错误"),
            ("de", "Fehler"),
            ("es", "error"),
            ("fr", "erreur"),
            ("ja", "エラー"),
            ("ko", "오류"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_invalid_input",
        HashMap::from([
            ("en", "invalid command-line input"),
            ("zh", "无效的命令行输入"),
            ("de", "ungültige Befehlszeileneingabe"),
            ("es", "entrada de línea de comandos no válida"),
            ("fr", "entrée de ligne de commande non valide"),
            ("ja", "無効なコマンドライン入力"),
            ("ko", "잘못된 명령줄 입력"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_unrecognized_subcommand",
        HashMap::from([
            ("en", "unrecognized subcommand '%{value}'"),
            ("zh", "无法识别的子命令“%{value}”"),
            ("de", "nicht erkannter Unterbefehl „%{value}“"),
            ("es", "subcomando no reconocido «%{value}»"),
            ("fr", "sous-commande non reconnue « %{value} »"),
            ("ja", "認識されないサブコマンド「%{value}」"),
            ("ko", "인식할 수 없는 하위 명령 '%{value}'"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_unexpected_argument",
        HashMap::from([
            ("en", "unexpected argument '%{value}' found"),
            ("zh", "发现意外的参数“%{value}”"),
            ("de", "unerwartetes Argument „%{value}“ gefunden"),
            ("es", "se encontró el argumento inesperado «%{value}»"),
            ("fr", "argument inattendu « %{value} » trouvé"),
            ("ja", "予期しない引数「%{value}」が見つかりました"),
            ("ko", "예기치 않은 인수 '%{value}'이(가) 발견되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_value_required",
        HashMap::from([
            (
                "en",
                "a value is required for '%{argument}' but none was supplied",
            ),
            ("zh", "“%{argument}”需要一个值，但未提供"),
            (
                "de",
                "für „%{argument}“ ist ein Wert erforderlich, es wurde jedoch keiner angegeben",
            ),
            (
                "es",
                "se requiere un valor para «%{argument}», pero no se proporcionó ninguno",
            ),
            (
                "fr",
                "une valeur est requise pour « %{argument} », mais aucune n’a été fournie",
            ),
            (
                "ja",
                "「%{argument}」には値が必要ですが、指定されていません",
            ),
            (
                "ko",
                "'%{argument}'에는 값이 필요하지만 제공되지 않았습니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_invalid_value",
        HashMap::from([
            ("en", "invalid value '%{value}' for '%{argument}'"),
            ("zh", "“%{argument}”的值“%{value}”无效"),
            ("de", "ungültiger Wert „%{value}“ für „%{argument}“"),
            ("es", "valor no válido «%{value}» para «%{argument}»"),
            ("fr", "valeur non valide « %{value} » pour « %{argument} »"),
            ("ja", "「%{argument}」の値「%{value}」は無効です"),
            ("ko", "'%{argument}'의 값 '%{value}'이(가) 잘못되었습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_tip",
        HashMap::from([
            ("en", "tip"),
            ("zh", "提示"),
            ("de", "Tipp"),
            ("es", "sugerencia"),
            ("fr", "conseil"),
            ("ja", "ヒント"),
            ("ko", "힌트"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_similar_subcommand",
        HashMap::from([
            ("en", "a similar subcommand exists: %{values}"),
            ("zh", "存在相似的子命令：%{values}"),
            ("de", "ein ähnlicher Unterbefehl existiert: %{values}"),
            ("es", "existe un subcomando similar: %{values}"),
            ("fr", "une sous-commande similaire existe : %{values}"),
            ("ja", "似たサブコマンドがあります: %{values}"),
            ("ko", "비슷한 하위 명령이 있습니다: %{values}"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_similar_argument",
        HashMap::from([
            ("en", "a similar argument exists: %{values}"),
            ("zh", "存在相似的参数：%{values}"),
            ("de", "ein ähnliches Argument existiert: %{values}"),
            ("es", "existe un argumento similar: %{values}"),
            ("fr", "un argument similaire existe : %{values}"),
            ("ja", "似た引数があります: %{values}"),
            ("ko", "비슷한 인수가 있습니다: %{values}"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_invalid_utf8_path",
        HashMap::from([
            ("en", "path '%{path}' is not valid UTF-8"),
            ("zh", "路径“%{path}”不是有效的 UTF-8"),
            ("de", "Pfad „%{path}“ ist kein gültiges UTF-8"),
            ("es", "la ruta «%{path}» no es UTF-8 válido"),
            ("fr", "le chemin « %{path} » n’est pas un UTF-8 valide"),
            ("ja", "パス「%{path}」は有効な UTF-8 ではありません"),
            ("ko", "경로 '%{path}'은(는) 유효한 UTF-8이 아닙니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_current_dir",
        HashMap::from([
            ("en", "failed to determine the current working directory"),
            ("zh", "无法确定当前工作目录"),
            (
                "de",
                "aktuelles Arbeitsverzeichnis konnte nicht ermittelt werden",
            ),
            (
                "es",
                "no se pudo determinar el directorio de trabajo actual",
            ),
            (
                "fr",
                "impossible de déterminer le répertoire de travail courant",
            ),
            ("ja", "現在の作業ディレクトリを特定できませんでした"),
            ("ko", "현재 작업 디렉터리를 확인할 수 없습니다"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_error_project_name_missing",
        HashMap::from([
            (
                "en",
                "could not infer a package name from '%{path}'; supply one with '--name'",
            ),
            (
                "zh",
                "无法从“%{path}”推断包名；请使用“--name”指定",
            ),
            (
                "de",
                "Paketname konnte nicht aus „%{path}“ abgeleitet werden; geben Sie ihn mit „--name“ an",
            ),
            (
                "es",
                "no se pudo deducir un nombre de paquete de «%{path}»; indique uno con «--name»",
            ),
            (
                "fr",
                "impossible de déduire un nom de paquet depuis « %{path} » ; précisez-en un avec « --name »",
            ),
            (
                "ja",
                "「%{path}」からパッケージ名を推測できませんでした。「--name」で指定してください",
            ),
            (
                "ko",
                "'%{path}'에서 패키지 이름을 유추할 수 없습니다. '--name'으로 지정하세요",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_hint_project_name",
        HashMap::from([
            (
                "en",
                "the package name defaults to the directory name '%{name}'; supply a valid one with '--name'",
            ),
            (
                "zh",
                "包名默认为目录名“%{name}”；请使用“--name”指定有效的包名",
            ),
            (
                "de",
                "der Paketname entspricht standardmäßig dem Verzeichnisnamen „%{name}“; geben Sie mit „--name“ einen gültigen an",
            ),
            (
                "es",
                "el nombre del paquete es, por defecto, el nombre del directorio «%{name}»; indique uno válido con «--name»",
            ),
            (
                "fr",
                "le nom du paquet est par défaut le nom du répertoire « %{name} » ; précisez-en un valide avec « --name »",
            ),
            (
                "ja",
                "パッケージ名は既定でディレクトリ名「%{name}」になります。「--name」で有効な名前を指定してください",
            ),
            (
                "ko",
                "패키지 이름은 기본적으로 디렉터리 이름 '%{name}'입니다. '--name'으로 유효한 이름을 지정하세요",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_more_information",
        HashMap::from([
            ("en", "For more information, try"),
            ("zh", "如需更多信息，请尝试"),
            ("de", "Weitere Informationen erhalten Sie mit"),
            ("es", "Para más información, pruebe"),
            ("fr", "Pour plus d’informations, essayez"),
            ("ja", "詳細については、次を試してください"),
            ("ko", "자세한 내용은 다음을 시도하세요"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_test",
        HashMap::from([
            ("en", "Runs project tests against saved baselines"),
            ("zh", "针对已保存的基线运行项目测试"),
            ("de", "Führt Projekttests gegen gespeicherte Basisdaten aus"),
            (
                "es",
                "Ejecuta las pruebas del proyecto frente a las referencias guardadas",
            ),
            (
                "fr",
                "Exécute les tests du projet par rapport aux références enregistrées",
            ),
            (
                "ja",
                "保存されたベースラインに対してプロジェクトテストを実行します",
            ),
            (
                "ko",
                "저장된 기준선과 비교하여 프로젝트 테스트를 실행합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_test_path",
        HashMap::from([
            (
                "en",
                "Path to the Hrafnix project directory (defaults to the current directory)",
            ),
            ("zh", "Hrafnix 项目目录的路径（默认为当前目录）"),
            (
                "de",
                "Pfad zum Hrafnix-Projektverzeichnis (Standard: aktuelles Verzeichnis)",
            ),
            (
                "es",
                "Ruta al directorio del proyecto de Hrafnix (predeterminada: directorio actual)",
            ),
            (
                "fr",
                "Chemin vers le répertoire du projet Hrafnix (par défaut : répertoire courant)",
            ),
            (
                "ja",
                "Hrafnix プロジェクトディレクトリへのパス（既定: 現在のディレクトリ）",
            ),
            (
                "ko",
                "Hrafnix 프로젝트 디렉터리 경로(기본값: 현재 디렉터리)",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_test_test",
        HashMap::from([
            (
                "en",
                "Test filename under tests/ to run (defaults to all tests)",
            ),
            ("zh", "要运行的 tests/ 下的测试文件名（默认运行所有测试）"),
            (
                "de",
                "Auszuführender Testdateiname unter tests/ (Standard: alle Tests)",
            ),
            (
                "es",
                "Nombre del archivo de prueba en tests/ que se ejecutará (predeterminado: todas las pruebas)",
            ),
            (
                "fr",
                "Nom du fichier de test sous tests/ à exécuter (par défaut : tous les tests)",
            ),
            (
                "ja",
                "実行する tests/ 配下のテストファイル名（既定: すべてのテスト）",
            ),
            (
                "ko",
                "실행할 tests/ 아래의 테스트 파일 이름(기본값: 모든 테스트)",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_test_case",
        HashMap::from([
            ("en", "Specific test case name to run"),
            ("zh", "要运行的特定测试用例名称"),
            ("de", "Name eines bestimmten auszuführenden Testfalls"),
            (
                "es",
                "Nombre del caso de prueba específico que se ejecutará",
            ),
            ("fr", "Nom du cas de test spécifique à exécuter"),
            ("ja", "実行する特定のテストケース名"),
            ("ko", "실행할 특정 테스트 케이스 이름"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_test_threads",
        HashMap::from([
            ("en", "Number of worker threads for simulation (0 = auto)"),
            ("zh", "用于模拟的工作线程数（0 = 自动）"),
            (
                "de",
                "Anzahl der Worker-Threads für die Simulation (0 = automatisch)",
            ),
            (
                "es",
                "Número de hilos de trabajo para la simulación (0 = automático)",
            ),
            (
                "fr",
                "Nombre de threads de travail pour la simulation (0 = auto)",
            ),
            ("ja", "シミュレーション用のワーカースレッド数（0 = 自動）"),
            ("ko", "시뮬레이션용 작업자 스레드 수(0 = 자동)"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_test_update",
        HashMap::from([
            (
                "en",
                "Write or refresh baseline .hxrc archives instead of comparing",
            ),
            ("zh", "写入或刷新基线 .hxrc 归档而不是进行比较"),
            (
                "de",
                "Basis-.hxrc-Archive schreiben oder aktualisieren statt zu vergleichen",
            ),
            (
                "es",
                "Escribir o actualizar los archivos de referencia .hxrc en lugar de comparar",
            ),
            (
                "fr",
                "Écrire ou actualiser les archives de référence .hxrc au lieu de comparer",
            ),
            (
                "ja",
                "比較の代わりにベースライン .hxrc アーカイブを作成または更新します",
            ),
            (
                "ko",
                "비교하는 대신 기준선 .hxrc 아카이브를 작성하거나 갱신합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_test_keep_results",
        HashMap::from([
            (
                "en",
                "Keep simulated test results under results/test/ even when tests pass",
            ),
            ("zh", "即使测试通过也在 results/test/ 下保留模拟测试结果"),
            (
                "de",
                "Simulierte Testergebnisse unter results/test/ auch bei bestandenen Tests behalten",
            ),
            (
                "es",
                "Conservar los resultados simulados en results/test/ incluso si las pruebas pasan",
            ),
            (
                "fr",
                "Conserver les résultats simulés dans results/test/ même si les tests réussissent",
            ),
            (
                "ja",
                "テストに合格した場合でもシミュレーション結果を results/test/ に残します",
            ),
            (
                "ko",
                "테스트가 통과하더라도 results/test/ 아래에 시뮬레이션 결과를 유지합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_batch",
        HashMap::from([
            (
                "en",
                "Runs project batch simulations with parameter overrides",
            ),
            ("zh", "使用参数覆盖运行项目批处理模拟"),
            (
                "de",
                "Führt Projekt-Batch-Simulationen mit Parameterüberschreibungen aus",
            ),
            (
                "es",
                "Ejecuta simulaciones por lotes del proyecto con anulaciones de parámetros",
            ),
            (
                "fr",
                "Exécute les simulations par lots du projet avec des remplacements de paramètres",
            ),
            (
                "ja",
                "パラメーター上書きを使用してプロジェクトのバッチシミュレーションを実行します",
            ),
            (
                "ko",
                "매개변수 재정의로 프로젝트 배치 시뮬레이션을 실행합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_batch_path",
        HashMap::from([
            ("en", "Path to the Hrafnix project directory"),
            ("zh", "Hrafnix 项目目录的路径"),
            ("de", "Pfad zum Hrafnix-Projektverzeichnis"),
            ("es", "Ruta al directorio del proyecto de Hrafnix"),
            ("fr", "Chemin vers le répertoire du projet Hrafnix"),
            ("ja", "Hrafnix プロジェクトディレクトリへのパス"),
            ("ko", "Hrafnix 프로젝트 디렉터리 경로"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_batch_batch",
        HashMap::from([
            ("en", "Batch filename under batch/ to run"),
            ("zh", "要运行的 batch/ 下的批处理文件名"),
            ("de", "Auszuführender Batch-Dateiname unter batch/"),
            (
                "es",
                "Nombre del archivo de lote en batch/ que se ejecutará",
            ),
            ("fr", "Nom du fichier de lot sous batch/ à exécuter"),
            ("ja", "実行する batch/ 配下のバッチファイル名"),
            ("ko", "실행할 batch/ 아래의 배치 파일 이름"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_batch_case",
        HashMap::from([
            ("en", "Specific batch case name to run"),
            ("zh", "要运行的特定批处理用例名称"),
            ("de", "Name eines bestimmten auszuführenden Batch-Falls"),
            ("es", "Nombre del caso de lote específico que se ejecutará"),
            ("fr", "Nom du cas de lot spécifique à exécuter"),
            ("ja", "実行する特定のバッチケース名"),
            ("ko", "실행할 특정 배치 케이스 이름"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_batch_threads",
        HashMap::from([
            ("en", "Number of worker threads for simulation (0 = auto)"),
            ("zh", "用于模拟的工作线程数（0 = 自动）"),
            (
                "de",
                "Anzahl der Worker-Threads für die Simulation (0 = automatisch)",
            ),
            (
                "es",
                "Número de hilos de trabajo para la simulación (0 = automático)",
            ),
            (
                "fr",
                "Nombre de threads de travail pour la simulation (0 = auto)",
            ),
            ("ja", "シミュレーション用のワーカースレッド数（0 = 自動）"),
            ("ko", "시뮬레이션용 작업자 스레드 수(0 = 자동)"),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_batch_single_file",
        HashMap::from([
            (
                "en",
                "Write each result as a single-file .hxrc archive instead of a .hxr folder",
            ),
            ("zh", "将每个结果写入单个 .hxrc 归档文件而不是 .hxr 文件夹"),
            (
                "de",
                "Jedes Ergebnis als einzelne .hxrc-Archivdatei statt als .hxr-Ordner schreiben",
            ),
            (
                "es",
                "Escribir cada resultado como un archivo .hxrc único en lugar de una carpeta .hxr",
            ),
            (
                "fr",
                "Écrire chaque résultat dans une archive .hxrc unique au lieu d’un dossier .hxr",
            ),
            (
                "ja",
                "各結果を .hxr フォルダーではなく単一ファイルの .hxrc アーカイブとして書き出します",
            ),
            (
                "ko",
                "각 결과를 .hxr 폴더 대신 단일 파일 .hxrc 아카이브로 작성합니다",
            ),
        ]),
    );
    translation_map.set_translation_key(
        "hrafnix_batch_print_result_path",
        HashMap::from([
            ("en", "Print one result path per line"),
            ("zh", "每行打印一个结果路径"),
            ("de", "Einen Ergebnispfad pro Zeile ausgeben"),
            ("es", "Imprimir una ruta de resultado por línea"),
            ("fr", "Afficher un chemin de résultat par ligne"),
            ("ja", "結果パスを 1 行に 1 つ出力します"),
            ("ko", "한 줄에 하나의 결과 경로를 출력합니다"),
        ]),
    );
}
