use super::*;

/// What a row says while something runs for its device.
fn doing_text(what: bt::Doing) -> &'static str {
    match what {
        bt::Doing::Pairing => t!("Сопряжение…", "Pairing…", ar: "جارٍ الاقتران…", ja: "ペアリング中…", pt: "Pareando…", zh: "正在配对…", cs: "Párování…", es: "Emparejando…", de: "Koppeln …", fr: "Association…", tr: "Eşleştiriliyor…", tw: "正在配對…", ko: "페어링 중…", uk: "Сполучення…", pl: "Parowanie…"),
        bt::Doing::Connecting => t!("Подключение…", "Connecting…", ar: "جارٍ الاتصال…", ja: "接続中…", pt: "Conectando…", zh: "正在连接…", cs: "Připojování…", es: "Conectando…", de: "Verbindung wird hergestellt …", fr: "Connexion…", tr: "Bağlanıyor…", tw: "正在連線…", ko: "연결 중…", uk: "Підключення…", pl: "Łączenie…"),
        bt::Doing::Disconnecting => t!("Отключение…", "Disconnecting…", ar: "جارٍ قطع الاتصال…", ja: "切断中…", pt: "Desconectando…", zh: "正在断开…", cs: "Odpojování…", es: "Desconectando…", de: "Wird getrennt …", fr: "Déconnexion…", tr: "Bağlantı kesiliyor…", tw: "正在中斷連線…", ko: "연결 끊는 중…", uk: "Відключення…", pl: "Rozłączanie…"),
        bt::Doing::Removing => t!("Удаление…", "Removing…", ar: "جارٍ الإزالة…", ja: "削除中…", pt: "Removendo…", zh: "正在移除…", cs: "Odebírání…", es: "Quitando…", de: "Wird entfernt …", fr: "Suppression…", tr: "Kaldırılıyor…", tw: "正在移除…", ko: "제거 중…", uk: "Видалення…", pl: "Usuwanie…"),
    }
}

pub(crate) fn bt_rows() -> Vec<Row> {
    let s = bt::state();
    let head = |x: &str| Row::Header(x.into());
    let label = if s.bt.is_some() { "Bluetooth".into() } else { t!("Bluetooth: адаптера нет", "Bluetooth: no adapter", ar: "Bluetooth: لا يوجد محوّل", ja: "Bluetooth: アダプターなし", pt: "Bluetooth: sem adaptador", zh: "蓝牙：没有适配器", es: "Bluetooth: no hay adaptador", de: "Bluetooth: kein Adapter", fr: "Bluetooth\u{00a0}: aucun adaptateur", tr: "Bluetooth: bağdaştırıcı yok", tw: "藍牙：找不到介面卡", uk: "Bluetooth: адаптера немає", pl: "Bluetooth: brak karty").into() };
    let mut rows = vec![head("Bluetooth"), Row::Switch(label, bt_on, Op::Bt), Row::Switch(t!("Режим «в самолёте»", "Airplane mode", ar: "وضع الطيران", ja: "機内モード", pt: "Modo avião", zh: "飞行模式", es: "Modo avión", de: "Flugzeugmodus", fr: "Mode avion", tr: "Uçak modu", tw: "飛航模式", uk: "Режим польоту", pl: "Tryb samolotowy").into(), air_on, Op::Air)];
    if s.bt == Some(true) {
        rows.push(head(t!("Сопряжённые устройства", "Paired devices", ar: "الأجهزة المقترنة", ja: "ペアリング済みデバイス", pt: "Dispositivos pareados", zh: "已配对设备", es: "Dispositivos emparejados", de: "Gekoppelte Geräte", fr: "Appareils associés", tr: "Eşleştirilmiş aygıtlar", tw: "已配對裝置", uk: "Сполучені пристрої", pl: "Sparowane urządzenia")));
        if s.paired.is_empty() {
            let title = t!("Пока нет сопряжённых устройств", "No paired devices yet", ar: "لا توجد أجهزة مقترنة بعد", ja: "ペアリング済みのデバイスはまだありません", pt: "Nenhum dispositivo pareado ainda", zh: "尚无已配对的设备", cs: "Zatím žádná spárovaná zařízení", es: "Aún no hay dispositivos emparejados", de: "Noch keine gekoppelten Geräte", fr: "Aucun appareil associé pour l’instant", tr: "Henüz eşleştirilmiş aygıt yok", tw: "尚無已配對的裝置", ko: "아직 페어링된 장치가 없습니다", uk: "Поки немає сполучених пристроїв", pl: "Brak sparowanych urządzeń");
            let how = t!("Наушники, мышь, клавиатура… Откройте «Найти устройства» ниже, чтобы добавить", "Headphones, a mouse, a keyboard… Open \"Find devices\" below to add one", ar: "سماعات أو ماوس أو لوحة مفاتيح… افتح \"البحث عن الأجهزة\" أدناه للإضافة", ja: "ヘッドホン、マウス、キーボードなど。下の「デバイスを検索」を開いて追加します", pt: "Fones, mouse, teclado… Abra \"Procurar dispositivos\" abaixo para adicionar", zh: "耳机、鼠标、键盘……打开下方的“查找设备”即可添加", cs: "Sluchátka, myš, klávesnice… Zařízení přidáte níže přes „Najít zařízení“", es: "Auriculares, ratón, teclado… Abre «Buscar dispositivos» abajo para añadir uno", de: "Kopfhörer, Maus, Tastatur … Zum Hinzufügen unten „Geräte suchen“ öffnen", fr: "Casque, souris, clavier… Ouvrez « Rechercher des appareils » ci-dessous pour en ajouter un", tr: "Kulaklık, fare, klavye… Eklemek için aşağıdaki \"Aygıtları bul\" bölümünü açın", tw: "耳機、滑鼠、鍵盤……開啟下方的「尋找裝置」即可新增", ko: "헤드폰, 마우스, 키보드… 아래의 '장치 찾기'를 열어 추가하세요", uk: "Навушники, миша, клавіатура… Відкрийте «Знайти пристрої» нижче, щоб додати", pl: "Słuchawki, mysz, klawiatura… Otwórz „Znajdź urządzenia” poniżej, aby dodać");
            rows.push(Row::Hint(Box::new(Row::State(title.into(), String::new(), Tone::Off)), how.into()));
        }
        for d in &s.paired {
            let st = if let Some(what) = s.doing(&d.id) { doing_text(what) } else if d.connected { t!("Подключено", "Connected", ar: "متصل", ja: "接続済み", pt: "Conectado", zh: "已连接", cs: "Připojeno", es: "Conectado", de: "Verbunden", fr: "Connecté", tr: "Bağlı", tw: "已連線", ko: "연결됨", uk: "Підключено", pl: "Połączono") } else { t!("Сопряжено", "Paired", ar: "مقترن", ja: "ペアリング済み", pt: "Pareado", zh: "已配对", cs: "Spárováno", es: "Emparejado", de: "Gekoppelt", fr: "Associé", tr: "Eşleştirildi", tw: "已配對", ko: "페어링됨", uk: "Сполучено", pl: "Sparowano") };
            rows.push(Row::Item(d.name.clone(), st.into(), Cmd::BtDevice(d.id.clone())));
        }
        rows.push(head(t!("Устройства поблизости", "Nearby devices", ar: "الأجهزة القريبة", ja: "近くのデバイス", pt: "Dispositivos próximos", zh: "附近的设备", es: "Dispositivos cercanos", de: "Geräte in der Nähe", fr: "Appareils à proximité", tr: "Yakındaki aygıtlar", tw: "附近的裝置", uk: "Пристрої поблизу", pl: "Urządzenia w pobliżu")));
        let fresh: Vec<_> = bt::unpaired(&s.nearby, &s.paired).collect();
        let found = if s.search == bt::Search::Running { t!("поиск…", "searching…", ar: "جارٍ البحث…", ja: "検索中…", pt: "procurando…", zh: "正在搜索…", cs: "vyhledávání…", es: "buscando…", de: "Suche läuft …", fr: "recherche…", tr: "aranıyor…", tw: "正在搜尋…", ko: "검색 중…", uk: "пошук…", pl: "wyszukiwanie…").into() } else if s.search == bt::Search::Ended && fresh.is_empty() { t!("ничего не найдено", "nothing found", ar: "لم يُعثر على شيء", ja: "見つかりませんでした", pt: "nada encontrado", zh: "未找到设备", cs: "nic nenalezeno", es: "no se encontró nada", de: "nichts gefunden", fr: "aucun résultat", tr: "bir şey bulunamadı", tw: "找不到裝置", ko: "찾은 장치 없음", uk: "нічого не знайдено", pl: "nic nie znaleziono").into() } else { String::new() };
        let find = Row::Item(t!("Найти устройства", "Find devices", ar: "البحث عن الأجهزة", ja: "デバイスを検索", pt: "Procurar dispositivos", zh: "查找设备", cs: "Najít zařízení", es: "Buscar dispositivos", de: "Geräte suchen", fr: "Rechercher des appareils", tr: "Aygıtları bul", tw: "尋找裝置", ko: "장치 찾기", uk: "Знайти пристрої", pl: "Znajdź urządzenia").into(), found, Cmd::BtScan(s.search != bt::Search::Folded));
        rows.push(Row::Hint(Box::new(find), t!("Сначала включите на устройстве режим сопряжения", "Put the device in pairing mode first", ar: "ضع الجهاز في وضع الاقتران أولاً", ja: "先にデバイスをペアリング モードにしてください", pt: "Primeiro coloque o dispositivo no modo de pareamento", zh: "请先让设备进入配对模式", cs: "Nejprve přepněte zařízení do režimu párování", es: "Primero pon el dispositivo en modo de emparejamiento", de: "Versetzen Sie das Gerät zuerst in den Kopplungsmodus", fr: "Mettez d’abord l’appareil en mode association", tr: "Önce aygıtı eşleştirme moduna alın", tw: "請先讓裝置進入配對模式", ko: "먼저 장치를 페어링 모드로 전환하세요", uk: "Спершу увімкніть на пристрої режим сполучення", pl: "Najpierw włącz w urządzeniu tryb parowania").into()));
        for d in fresh {
            let st = s.doing(&d.id).map_or(t!("Сопрячь", "Pair", ar: "إقران", ja: "ペアリング", pt: "Parear", zh: "配对", cs: "Spárovat", es: "Emparejar", de: "Koppeln", fr: "Associer", tr: "Eşleştir", tw: "配對", ko: "페어링", uk: "Сполучити", pl: "Sparuj"), doing_text);
            rows.push(Row::Item(d.name.clone(), st.into(), Cmd::BtPair(d.id.clone())));
        }
        // Explorer's tray icon for this is gone without Explorer (#341)
        rows.push(head(t!("Передача файлов", "File transfer", ar: "نقل الملفات", ja: "ファイル転送", pt: "Transferência de arquivos", zh: "文件传输", es: "Transferencia de archivos", de: "Dateiübertragung", fr: "Transfert de fichiers", tr: "Dosya aktarımı", tw: "檔案傳輸", uk: "Передача файлів", pl: "Transfer plików")));
        rows.push(Row::Item(t!("Отправить файлы", "Send files", ar: "إرسال الملفات", ja: "ファイルを送信", pt: "Enviar arquivos", zh: "发送文件", es: "Enviar archivos", de: "Dateien senden", fr: "Envoyer des fichiers", tr: "Dosya gönder", tw: "傳送檔案", uk: "Надіслати файли", pl: "Wyślij pliki").into(), String::new(), Cmd::BtFiles("-send")));
        rows.push(Row::Item(t!("Получить файлы", "Receive files", ar: "تلقّي الملفات", ja: "ファイルを受信", pt: "Receber arquivos", zh: "接收文件", es: "Recibir archivos", de: "Dateien empfangen", fr: "Recevoir des fichiers", tr: "Dosya al", tw: "接收檔案", uk: "Отримати файли", pl: "Odbierz pliki").into(), String::new(), Cmd::BtFiles("-receive")));
    }
    rows
}
