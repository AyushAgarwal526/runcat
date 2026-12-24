//! Every text the app shows, in each language: English, German, Spanish, French, Japanese, Korean, Simplified and Traditional Chinese.

use std::sync::OnceLock;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

pub struct Text([&'static str; 8]);

impl Text {
    pub fn get(&self) -> &'static str {
        self.0[language()]
    }

    pub fn with(&self, value: &str) -> String {
        self.get().replace("{0}", value)
    }
}

fn language() -> usize {
    static LANGUAGE: OnceLock<usize> = OnceLock::new();
    *LANGUAGE.get_or_init(|| index_of(unsafe { GetUserDefaultUILanguage() }))
}

fn index_of(language_id: u16) -> usize {
    match (language_id & 0x3FF, language_id) {
        (0x07, _) => 1,
        (0x0A, _) => 2,
        (0x0C, _) => 3,
        (0x11, _) => 4,
        (0x12, _) => 5,
        (0x04, 0x0404 | 0x0C04 | 0x1404 | 0x7C04) => 7,
        (0x04, _) => 6,
        _ => 0,
    }
}

pub const MENU_RUNNER: Text = Text([
    "Runner",
    "Läufer",
    "Corredor",
    "Coureur",
    "ランナー",
    "러너",
    "跑步者",
    "跑步者",
]);
pub const MENU_THEME: Text = Text([
    "Theme",
    "Design",
    "Tema",
    "Thème",
    "テーマ",
    "테마",
    "主题",
    "主題",
]);
pub const MENU_FPS_LIMIT: Text = Text([
    "FPS Max Limit",
    "FPS-Maximallimit",
    "Límite Máximo de FPS",
    "Limite FPS maximale",
    "FPSの上限",
    "최대 FPS 제한",
    "FPS 最大限制",
    "FPS 最大限制",
]);
pub const MENU_LAUNCH_AT_STARTUP: Text = Text([
    "Launch at startup",
    "Beim Start ausführen",
    "Ejecutar al inicio",
    "Lancer au démarrage",
    "スタートアップ時に起動",
    "윈도우 시작 시 자동 실행",
    "跟随 Windows 启动",
    "跟隨 Windows 啟動",
]);
pub const MENU_SETTINGS: Text = Text([
    "Settings",
    "Einstellungen",
    "Ajustes",
    "Paramètres",
    "設定",
    "설정",
    "设置",
    "設定",
]);
pub const MENU_ENDLESS_GAME: Text = Text([
    "Endless Game",
    "Endlosspiel",
    "Juego Sin Fin",
    "Jeu sans fin",
    "エンドレスゲーム",
    "무한 게임",
    "无尽游戏",
    "無盡遊戲",
]);
pub const MENU_OPEN_PROJECT_PAGE: Text = Text([
    "Open Project Page",
    "Projektseite öffnen",
    "Abrir página del proyecto",
    "Ouvrir la page du projet",
    "プロジェクトページを開く",
    "프로젝트 페이지 열기",
    "打开项目页面",
    "開啟專案頁面",
]);
pub const MENU_EXIT: Text = Text([
    "Exit",
    "Beenden",
    "Salir",
    "Quitter",
    "終了",
    "종료",
    "退出",
    "結束",
]);
pub const THEME_SYSTEM: Text = Text([
    "System",
    "System",
    "Sistema",
    "Système",
    "システム",
    "시스템 설정 사용",
    "系统",
    "系統",
]);
pub const THEME_LIGHT: Text = Text([
    "Light",
    "Hell",
    "Claro",
    "Clair",
    "ライト",
    "라이트 모드",
    "浅色",
    "淺色",
]);
pub const THEME_DARK: Text = Text([
    "Dark",
    "Dunkel",
    "Oscuro",
    "Sombre",
    "ダーク",
    "다크 모드",
    "深色",
    "深色",
]);
pub const MENU_TEMPERATURE_UNIT: Text = Text([
    "Temperature Unit",
    "Temperatureinheit",
    "Unidad de temperatura",
    "Unité de température",
    "温度単位",
    "온도 단위",
    "温度单位",
    "溫度單位",
]);
pub const TEMPERATURE_UNIT_SYSTEM: Text = Text([
    "System",
    "System",
    "Sistema",
    "Système",
    "システム",
    "시스템",
    "系统",
    "系統",
]);
pub const TEMPERATURE_UNIT_CELSIUS: Text = Text([
    "Celsius",
    "Celsius",
    "Celsius",
    "Celsius",
    "摂氏",
    "섭씨",
    "摄氏",
    "攝氏",
]);
pub const TEMPERATURE_UNIT_FAHRENHEIT: Text = Text([
    "Fahrenheit",
    "Fahrenheit",
    "Fahrenheit",
    "Fahrenheit",
    "華氏",
    "화씨",
    "华氏",
    "華氏",
]);
pub const RUNNER_CAT: Text = Text([
    "Cat",
    "Katze",
    "Gato",
    "Chat",
    "ネコ",
    "고양이",
    "猫咪",
    "貓咪",
]);
pub const RUNNER_PARROT: Text = Text([
    "Parrot",
    "Papagei",
    "Loro",
    "Perroquet",
    "オウム",
    "앵무새",
    "鹦鹉",
    "鸚鵡",
]);
pub const RUNNER_HORSE: Text = Text([
    "Horse",
    "Pferd",
    "Caballo",
    "Cheval",
    "早馬",
    "말",
    "马",
    "馬",
]);
pub const MESSAGE_APP_LAUNCHED: Text = Text([
    "App has launched. If the icon is not on the taskbar, it has been omitted, so please move it manually and pin it.",
    "Die App wurde gestartet. Wenn das Symbol nicht in der Taskleiste angezeigt wird, wurde es ausgeblendet. Bitte verschieben Sie es manuell und heften Sie es an.",
    "La aplicación se ha iniciado. Si el ícono no aparece en la barra de tareas, puede estar oculto; por favor muévelo manualmente y fíjalo.",
    "L'application a démarré. Si l'icône n'apparaît pas dans la barre des tâches, elle a peut-être été masquée ; veuillez la déplacer manuellement et l'épingler.",
    "アプリが起動しました。タスクバーにアイコンが表示されていない場合は、省略されているので手動で移動してピン留めしてください。",
    "앱이 실행되었습니다. 작업 표시줄에 아이콘이 보이지 않는다면 숨겨진 아이콘 영역에 있을 수 있으니, 직접 드래그하여 작업 표시줄에 고정해 주세요.",
    "应用已启动。如果图标不在任务栏上，则表示该应用已被省略，请手动移动并将其固定。",
    "應用程式已啟動。如果圖示不在工作列上，表示已被省略，請手動移動並固定它。",
]);
pub const MESSAGE_WARNING: Text = Text([
    "Warning",
    "Warnung",
    "Advertencia",
    "Avertissement",
    "警告",
    "경고",
    "警告",
    "警告",
]);
pub const WINDOW_ENDLESS_GAME: Text = Text([
    "Endless Game",
    "Endlosspiel",
    "Juego Sin Fin",
    "Jeu sans fin",
    "エンドレスゲーム",
    "무한 게임",
    "无尽游戏",
    "無盡遊戲",
]);
pub const GAME_PRESS_SPACE_TO_PLAY: Text = Text([
    "Press space to play.",
    "Leertaste drücken zum Spielen.",
    "Presiona espacio para jugar.",
    "Appuyez sur espace pour jouer.",
    "スペースキーでスタート",
    "스페이스바를 눌러 시작하세요.",
    "按空格键开始。",
    "按空白鍵開始。",
]);
pub const GAME_GAME_OVER: Text = Text([
    "GAME OVER",
    "SPIEL VORBEI",
    "FIN DEL JUEGO",
    "GAME OVER",
    "ゲームオーバー",
    "게임 오버",
    "游戏结束",
    "遊戲結束",
]);
pub const STAT_CPU: Text = Text([
    "CPU",
    "CPU",
    "CPU",
    "CPU",
    "CPU",
    "CPU",
    "CPU",
    "CPU",
]);
pub const STAT_GPU: Text = Text([
    "GPU",
    "GPU",
    "GPU",
    "GPU",
    "GPU",
    "GPU",
    "GPU",
    "GPU",
]);
pub const STAT_MEMORY: Text = Text([
    "Memory",
    "Arbeitsspeicher",
    "Memoria",
    "Mémoire",
    "メモリ",
    "메모리",
    "内存",
    "記憶體",
]);
pub const STAT_DRIVE: Text = Text([
    "{0} Drive",
    "Laufwerk {0}",
    "Disco {0}",
    "Disque {0}",
    "{0}ドライブ",
    "{0} 드라이브",
    "{0} 盘",
    "{0} 槽",
]);
pub const STAT_NETWORK: Text = Text([
    "Network",
    "Netzwerk",
    "Red",
    "Réseau",
    "ネットワーク",
    "네트워크",
    "网络",
    "網路",
]);
pub const MESSAGE_CPU_UNAVAILABLE: Text = Text([
    "Failed to get CPU usage. Unable to update running speed.",
    "CPU-Auslastung konnte nicht abgerufen werden. Die Laufgeschwindigkeit kann nicht aktualisiert werden.",
    "No se pudo obtener el uso de la CPU. No es posible actualizar la velocidad del corredor.",
    "Impossible d'obtenir l'utilisation du CPU. Impossible de mettre à jour la vitesse du coureur.",
    "CPU使用率の取得ができません。走る速度を更新できません。",
    "CPU 사용량을 가져오지 못했습니다. 러너의 달리기 속도를 갱신할 수 없습니다.",
    "获取 CPU 使用率失败。无法更新运行速度。",
    "取得 CPU 使用率失敗。無法更新執行速度。",
]);
pub const MENU_SPEED_SOURCE: Text = Text([
    "Speed based on",
    "Geschwindigkeit basierend auf",
    "Velocidad basada en",
    "Vitesse basée sur",
    "速度の基準",
    "달리기 속도 기준",
    "速度来源",
    "速度來源",
]);
pub const GAME_NEW_RECORD: Text = Text([
    "New Record",
    "Neuer Rekord",
    "Nuevo Récord",
    "Nouveau record",
    "新記録",
    "최고 기록 달성!",
    "新纪录",
    "新紀錄",
]);
pub const STAT_TEMPERATURE: Text = Text([
    "Temperature",
    "Temperatur",
    "Temperatura",
    "Température",
    "温度",
    "온도",
    "温度",
    "溫度",
]);
pub const MENU_CUSTOM_RUNNERS: Text = Text([
    "Custom Runners...",
    "Benutzerdefinierte Runner...",
    "Runners personalizados...",
    "Runners personnalisés...",
    "カスタムランナー...",
    "커스텀 러너 설정...",
    "自定义跑步者...",
    "自訂跑步者...",
]);
pub const WINDOW_CUSTOM_RUNNERS: Text = Text([
    "Custom Runners",
    "Benutzerdefinierte Runner",
    "Runners personalizados",
    "Runners personnalisés",
    "カスタムランナー",
    "커스텀 러너",
    "自定义跑步者",
    "自訂跑步者",
]);
pub const CUSTOM_RUNNER_ADDED_RUNNERS: Text = Text([
    "Custom Runners:",
    "Benutzerdefinierte Runner:",
    "Runners personalizados:",
    "Runners personnalisés :",
    "カスタムランナー:",
    "추가된 러너 목록:",
    "自定义跑步者:",
    "自訂跑步者:",
]);
pub const CUSTOM_RUNNER_NAME: Text = Text([
    "Runner Name:",
    "Runner-Name:",
    "Nombre del runner:",
    "Nom du runner :",
    "ランナー名:",
    "러너 이름:",
    "跑步者名称:",
    "跑步者名稱:",
]);
pub const CUSTOM_RUNNER_ADD_FRAMES: Text = Text([
    "Add Frames...",
    "Frames hinzufügen...",
    "Añadir fotogramas...",
    "Ajouter des images...",
    "フレーム追加...",
    "프레임 추가...",
    "添加帧...",
    "新增影格...",
]);
pub const CUSTOM_RUNNER_REMOVE_FRAME: Text = Text([
    "Remove Frame",
    "Frame entfernen",
    "Eliminar fotograma",
    "Supprimer l'image",
    "フレームを削除",
    "프레임 삭제",
    "删除帧",
    "刪除影格",
]);
pub const CUSTOM_RUNNER_SAVE: Text = Text([
    "Save",
    "Speichern",
    "Guardar",
    "Enregistrer",
    "保存",
    "저장",
    "保存",
    "儲存",
]);
pub const CUSTOM_RUNNER_DELETE: Text = Text([
    "Delete",
    "Entfernen",
    "Eliminar",
    "Supprimer",
    "削除",
    "삭제",
    "删除",
    "刪除",
]);
pub const CUSTOM_RUNNER_REQUIREMENTS: Text = Text([
    "Format: PNG | Max Dimensions: 32x32px",
    "Format: PNG | Max Abmessungen: 32x32px",
    "Formato: PNG | Dimensiones máx: 32x32px",
    "Format : PNG | Dimensions max : 32x32px",
    "形式: PNG | 最大サイズ: 32x32px",
    "포맷: PNG | 최대 크기: 32x32px",
    "格式: PNG | 最大尺寸: 32x32px",
    "格式: PNG | 最大尺寸: 32x32px",
]);
pub const CUSTOM_RUNNER_CONFIRM_OVERWRITE: Text = Text([
    "A runner with this name already exists. Overwrite?",
    "Ein Runner mit diesem Namen existiert bereits. Überschreiben?",
    "Ya existe un runner con este nombre. ¿Sobrescribir?",
    "Un runner avec ce nom existe déjà. Écraser ?",
    "同名のランナーが既に存在します。上書きしますか？",
    "같은 이름의 러너가 이미 존재합니다. 덮어쓰시겠습니까?",
    "同名跑步者已存在。是否覆盖？",
    "同名跑步者已存在。是否覆蓋？",
]);
pub const CUSTOM_RUNNER_CONFIRM_DELETE: Text = Text([
    "Delete runner \"{0}\"?",
    "Runner \"{0}\" löschen?",
    "¿Eliminar runner \"{0}\"?",
    "Supprimer le runner « {0} » ?",
    "ランナー「{0}」を削除しますか？",
    "\"{0}\" 러너를 삭제하시겠습니까?",
    "删除跑步者\"{0}\"？",
    "刪除跑步者「{0}」？",
]);
pub const CUSTOM_RUNNER_REQUIREMENTS_LABEL: Text = Text([
    "Requirements:",
    "Anforderungen:",
    "Requisitos:",
    "Exigences :",
    "要件:",
    "요구 사양:",
    "要求:",
    "需求:",
]);
pub const CUSTOM_RUNNER_FRAMES_LABEL: Text = Text([
    "Frames:",
    "Frames:",
    "Fotogramas:",
    "Images :",
    "フレーム:",
    "프레임:",
    "帧:",
    "影格:",
]);
pub const CUSTOM_RUNNER_PREVIEW: Text = Text([
    "Preview:",
    "Vorschau:",
    "Vista previa:",
    "Aperçu :",
    "プレビュー:",
    "미리보기:",
    "预览:",
    "預覽:",
]);
pub const CUSTOM_RUNNER_PREVIEW_SPEED: Text = Text([
    "Preview Speed:",
    "Vorschaugeschwindigkeit:",
    "Velocidad de vista previa:",
    "Vitesse d'aperçu :",
    "プレビュー速度:",
    "미리보기 속도:",
    "预览速度:",
    "預覽速度:",
]);
pub const STAT_TOP_PROCESS: Text = Text([
    "Top Process",
    "Top-Prozess",
    "Proceso principal",
    "Processus principal",
    "トッププロセス",
    "상위 프로세스",
    "占用最高的进程",
    "佔用最高的處理程序",
]);
pub const MESSAGE_HIGH_CPU: Text = Text([
    "High CPU usage",
    "Hohe CPU-Auslastung",
    "Uso elevado de la CPU",
    "Utilisation élevée du CPU",
    "CPU使用率が高くなっています",
    "높은 CPU 사용량",
    "CPU 使用率过高",
    "CPU 使用率過高",
]);
pub const CUSTOM_RUNNER_SAVE_FAILED: Text = Text([
    "The runner could not be saved. Check your free disk space and try again.",
    "Der Runner konnte nicht gespeichert werden. Prüfen Sie den freien Speicherplatz und versuchen Sie es erneut.",
    "No se pudo guardar el runner. Comprueba el espacio libre en disco e inténtalo de nuevo.",
    "Impossible d'enregistrer le runner. Vérifiez l'espace disque disponible et réessayez.",
    "ランナーを保存できませんでした。ディスクの空き容量を確認して、もう一度お試しください。",
    "러너를 저장하지 못했습니다. 디스크 여유 공간을 확인한 후 다시 시도하세요.",
    "无法保存跑步者。请检查磁盘可用空间后重试。",
    "無法儲存跑步者。請檢查磁碟可用空間後再試一次。",
]);
pub const STAT_FANS: Text = Text([
    "Fans",
    "Lüfter",
    "Ventiladores",
    "Ventilateurs",
    "ファン",
    "팬",
    "风扇",
    "風扇",
]);
