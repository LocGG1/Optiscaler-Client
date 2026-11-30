import type { LibraryErrorCode } from "./library.ts";

const english = {
  games: "Games", search: "Search games…", clear: "Clear", retry: "Retry",
  loading: "Opening the library…", empty: "The library is empty.", noMatches: "No matching games.",
  warnings: "Some records have a missing ID, a duplicate ID or an unknown platform.",
  manual: "Manual", custom: "Custom", unknown: "Unknown",
  errors: {
    sourceRequired: "Start the app with the absolute path to a copy of games.json.",
    invalidSource: "Select a regular games.json file using its absolute path.",
    notFound: "The library copy could not be found.",
    accessDenied: "Access to the library copy was denied.",
    invalidJson: "The library copy contains invalid JSON.",
    invalidRecord: "The JSON does not contain a compatible game list.",
    tooLarge: "The library copy exceeds 16 MiB or 10,000 records.",
    unavailable: "The library copy could not be read.",
  },
};

type Translation = [
  games: string, search: string, clear: string, retry: string, loading: string,
  empty: string, noMatches: string, warnings: string, manual: string, custom: string, unknown: string,
  errors: [required: string, source: string, missing: string, denied: string, json: string,
    record: string, size: string, unavailable: string],
];

const translations: Record<string, Translation> = {
  "pt-BR": [
    "Jogos", "Buscar jogos…", "Limpar", "Tentar novamente", "Abrindo a biblioteca…",
    "A biblioteca está vazia.", "Nenhum jogo encontrado.",
    "Há registros com ID ausente, ID duplicado ou plataforma desconhecida.", "Manual", "Personalizado", "Desconhecida",
    ["Inicie o aplicativo com o caminho absoluto de uma cópia de games.json.",
      "Use o caminho absoluto de um arquivo games.json regular.",
      "A cópia da biblioteca não foi encontrada.", "O acesso à cópia da biblioteca foi negado.",
      "A cópia da biblioteca contém JSON inválido.", "O JSON não contém uma lista de jogos compatível.",
      "A cópia da biblioteca excede 16 MiB ou 10.000 registros.", "Não foi possível ler a cópia da biblioteca."],
  ],
  de: [
    "Spiele", "Spiele suchen…", "Leeren", "Erneut versuchen", "Bibliothek wird geöffnet…",
    "Die Bibliothek ist leer.", "Keine passenden Spiele.",
    "Einträge mit fehlender ID, doppelter ID oder unbekannter Plattform gefunden.", "Manuell", "Benutzerdefiniert", "Unbekannt",
    ["Starten Sie die App mit dem absoluten Pfad zu einer Kopie von games.json.",
      "Geben Sie den absoluten Pfad einer regulären games.json-Datei an.",
      "Die Bibliothekskopie wurde nicht gefunden.", "Der Zugriff auf die Bibliothekskopie wurde verweigert.",
      "Die Bibliothekskopie enthält ungültiges JSON.", "Das JSON enthält keine kompatible Spielliste.",
      "Die Bibliothekskopie überschreitet 16 MiB oder 10.000 Einträge.", "Die Bibliothekskopie konnte nicht gelesen werden."],
  ],
  es: [
    "Juegos", "Buscar juegos…", "Limpiar", "Reintentar", "Abriendo la biblioteca…",
    "La biblioteca está vacía.", "No hay juegos que coincidan.",
    "Hay registros sin ID, con ID duplicado o con una plataforma desconocida.", "Manual", "Personalizado", "Desconocida",
    ["Inicia la aplicación con la ruta absoluta a una copia de games.json.",
      "Usa la ruta absoluta de un archivo games.json regular.",
      "No se encontró la copia de la biblioteca.", "Se denegó el acceso a la copia de la biblioteca.",
      "La copia de la biblioteca contiene JSON no válido.", "El JSON no contiene una lista de juegos compatible.",
      "La copia de la biblioteca supera los 16 MiB o los 10.000 registros.", "No se pudo leer la copia de la biblioteca."],
  ],
  fr: [
    "Jeux", "Rechercher des jeux…", "Effacer", "Réessayer", "Ouverture de la bibliothèque…",
    "La bibliothèque est vide.", "Aucun jeu correspondant.",
    "Certaines entrées ont un identifiant manquant, un identifiant en double ou une plateforme inconnue.", "Manuel", "Personnalisé", "Inconnue",
    ["Lancez l’application avec le chemin absolu d’une copie de games.json.",
      "Indiquez le chemin absolu d’un fichier games.json ordinaire.",
      "La copie de la bibliothèque est introuvable.", "L’accès à la copie de la bibliothèque a été refusé.",
      "La copie de la bibliothèque contient du JSON invalide.", "Le JSON ne contient pas de liste de jeux compatible.",
      "La copie de la bibliothèque dépasse 16 Mio ou 10 000 entrées.", "Impossible de lire la copie de la bibliothèque."],
  ],
  it: [
    "Giochi", "Cerca giochi…", "Cancella", "Riprova", "Apertura della libreria…",
    "La libreria è vuota.", "Nessun gioco corrispondente.",
    "Alcune voci hanno un ID mancante, un ID duplicato o una piattaforma sconosciuta.", "Manuale", "Personalizzato", "Sconosciuta",
    ["Avvia l’app con il percorso assoluto di una copia di games.json.",
      "Usa il percorso assoluto di un file games.json regolare.",
      "La copia della libreria non è stata trovata.", "Accesso alla copia della libreria negato.",
      "La copia della libreria contiene JSON non valido.", "Il JSON non contiene un elenco di giochi compatibile.",
      "La copia della libreria supera 16 MiB o 10.000 voci.", "Impossibile leggere la copia della libreria."],
  ],
  ja: [
    "ゲーム", "ゲームを検索…", "クリア", "再試行", "ライブラリを開いています…",
    "ライブラリは空です。", "一致するゲームがありません。",
    "ID がない、ID が重複している、またはプラットフォームが不明な項目があります。", "手動", "カスタム", "不明",
    ["games.json のコピーの絶対パスを指定してアプリを起動してください。",
      "通常の games.json ファイルの絶対パスを指定してください。",
      "ライブラリのコピーが見つかりません。", "ライブラリのコピーへのアクセスが拒否されました。",
      "ライブラリのコピーに無効な JSON が含まれています。", "JSON に互換性のあるゲーム一覧がありません。",
      "ライブラリのコピーが 16 MiB または 10,000 件を超えています。", "ライブラリのコピーを読み取れませんでした。"],
  ],
  ko: [
    "게임", "게임 검색…", "지우기", "다시 시도", "라이브러리 여는 중…",
    "라이브러리가 비어 있습니다.", "검색 결과가 없습니다.",
    "ID가 없거나 중복되거나 플랫폼을 알 수 없는 항목이 있습니다.", "수동", "사용자 지정", "알 수 없음",
    ["games.json 복사본의 절대 경로를 지정하여 앱을 시작하세요.",
      "일반 games.json 파일의 절대 경로를 사용하세요.",
      "라이브러리 복사본을 찾을 수 없습니다.", "라이브러리 복사본에 대한 액세스가 거부되었습니다.",
      "라이브러리 복사본의 JSON이 잘못되었습니다.", "JSON에 호환되는 게임 목록이 없습니다.",
      "라이브러리 복사본이 16 MiB 또는 10,000개 항목을 초과합니다.", "라이브러리 복사본을 읽을 수 없습니다."],
  ],
  nl: [
    "Games", "Games zoeken…", "Wissen", "Opnieuw proberen", "Bibliotheek openen…",
    "De bibliotheek is leeg.", "Geen overeenkomende games.",
    "Sommige items hebben een ontbrekende ID, dubbele ID of onbekend platform.", "Handmatig", "Aangepast", "Onbekend",
    ["Start de app met het absolute pad naar een kopie van games.json.",
      "Gebruik het absolute pad naar een regulier games.json-bestand.",
      "De bibliotheekkopie is niet gevonden.", "Toegang tot de bibliotheekkopie is geweigerd.",
      "De bibliotheekkopie bevat ongeldige JSON.", "De JSON bevat geen compatibele gamelijst.",
      "De bibliotheekkopie bevat meer dan 16 MiB of 10.000 items.", "De bibliotheekkopie kon niet worden gelezen."],
  ],
  pl: [
    "Gry", "Szukaj gier…", "Wyczyść", "Ponów próbę", "Otwieranie biblioteki…",
    "Biblioteka jest pusta.", "Brak pasujących gier.",
    "Niektóre wpisy nie mają identyfikatora, mają powielony identyfikator lub nieznaną platformę.", "Ręcznie", "Niestandardowa", "Nieznana",
    ["Uruchom aplikację, podając ścieżkę bezwzględną do kopii games.json.",
      "Podaj ścieżkę bezwzględną do zwykłego pliku games.json.",
      "Nie znaleziono kopii biblioteki.", "Odmówiono dostępu do kopii biblioteki.",
      "Kopia biblioteki zawiera nieprawidłowy JSON.", "JSON nie zawiera zgodnej listy gier.",
      "Kopia biblioteki przekracza 16 MiB lub 10 000 wpisów.", "Nie udało się odczytać kopii biblioteki."],
  ],
  ru: [
    "Игры", "Поиск игр…", "Очистить", "Повторить", "Открытие библиотеки…",
    "Библиотека пуста.", "Подходящих игр нет.",
    "У некоторых записей отсутствует или повторяется ID либо указана неизвестная платформа.", "Вручную", "Пользовательская", "Неизвестная",
    ["Запустите приложение, указав абсолютный путь к копии games.json.",
      "Укажите абсолютный путь к обычному файлу games.json.",
      "Копия библиотеки не найдена.", "Доступ к копии библиотеки запрещён.",
      "Копия библиотеки содержит недопустимый JSON.", "В JSON нет совместимого списка игр.",
      "Копия библиотеки превышает 16 МиБ или содержит более 10 000 записей.", "Не удалось прочитать копию библиотеки."],
  ],
  tr: [
    "Oyunlar", "Oyun ara…", "Temizle", "Yeniden dene", "Kitaplık açılıyor…",
    "Kitaplık boş.", "Eşleşen oyun yok.",
    "Bazı kayıtlarda eksik kimlik, yinelenen kimlik veya bilinmeyen platform var.", "Elle", "Özel", "Bilinmeyen",
    ["Uygulamayı bir games.json kopyasının mutlak yoluyla başlatın.",
      "Normal bir games.json dosyasının mutlak yolunu kullanın.",
      "Kitaplık kopyası bulunamadı.", "Kitaplık kopyasına erişim reddedildi.",
      "Kitaplık kopyası geçersiz JSON içeriyor.", "JSON uyumlu bir oyun listesi içermiyor.",
      "Kitaplık kopyası 16 MiB veya 10.000 kayıt sınırını aşıyor.", "Kitaplık kopyası okunamadı."],
  ],
  "zh-CN": [
    "游戏", "搜索游戏…", "清除", "重试", "正在打开游戏库…",
    "游戏库为空。", "没有匹配的游戏。",
    "部分记录缺少 ID、ID 重复或平台未知。", "手动", "自定义", "未知",
    ["请使用 games.json 副本的绝对路径启动应用。",
      "请使用常规 games.json 文件的绝对路径。",
      "找不到游戏库副本。", "访问游戏库副本被拒绝。",
      "游戏库副本包含无效的 JSON。", "JSON 不包含兼容的游戏列表。",
      "游戏库副本超过 16 MiB 或 10,000 条记录。", "无法读取游戏库副本。"],
  ],
  "zh-TW": [
    "遊戲", "搜尋遊戲…", "清除", "重試", "正在開啟遊戲庫…",
    "遊戲庫是空的。", "沒有符合的遊戲。",
    "部分記錄缺少 ID、ID 重複或平台未知。", "手動", "自訂", "未知",
    ["請使用 games.json 副本的絕對路徑啟動應用程式。",
      "請使用一般 games.json 檔案的絕對路徑。",
      "找不到遊戲庫副本。", "存取遊戲庫副本遭拒。",
      "遊戲庫副本包含無效的 JSON。", "JSON 不含相容的遊戲清單。",
      "遊戲庫副本超過 16 MiB 或 10,000 筆記錄。", "無法讀取遊戲庫副本。"],
  ],
};

export function getMessages(languages: readonly string[]): [string, typeof english] {
  for (const language of languages) {
    const tag = language.toLowerCase();
    const base = tag.split("-")[0] ?? "";
    if (base === "en") return ["en", english];
    const locale = base === "pt" ? "pt-BR"
      : base === "zh" ? (/^zh-(hant|tw|hk|mo)(-|$)/.test(tag) ? "zh-TW" : "zh-CN")
      : base;
    const translation = Object.hasOwn(translations, locale) ? translations[locale] : undefined;
    if (!translation) continue;
    const [games, search, clear, retry, loading, empty, noMatches, warnings, manual, custom, unknown,
      [sourceRequired, invalidSource, notFound, accessDenied, invalidJson, invalidRecord, tooLarge, unavailable],
    ] = translation;

    const errors: Record<LibraryErrorCode, string> = {
      sourceRequired, invalidSource, notFound, accessDenied, invalidJson, invalidRecord, tooLarge, unavailable,
    };
    return [locale, { games, search, clear, retry, loading, empty, noMatches, warnings, manual, custom, unknown, errors }];
  }
  return ["en", english];
}
