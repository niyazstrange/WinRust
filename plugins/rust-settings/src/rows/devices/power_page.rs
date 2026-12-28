use super::*;

pub(crate) fn power_rows() -> Vec<Row> {
    let head = |s: &str| Row::Header(s.into());
    [
        vec![
            head(t!("Питание", "Power", ar: "الطاقة", ja: "電源", pt: "Energia", zh: "电源", es: "Energía", de: "Energie", fr: "Alimentation", tr: "Güç", tw: "電源", ko: "전원", uk: "Живлення", pl: "Zasilanie")),
            Row::Cycle(t!("Батарея", "Battery", ar: "البطارية", ja: "バッテリー", pt: "Bateria", zh: "电池", es: "Batería", de: "Akku", fr: "Batterie", tr: "Pil", tw: "電池", ko: "배터리", uk: "Батарея", pl: "Bateria").into(), power::battery_text, Op::Nop),
            Row::Cycle(t!("Схема питания", "Power plan", ar: "خطة الطاقة", ja: "電源プラン", pt: "Plano de energia", zh: "电源计划", es: "Plan de energía", de: "Energiesparplan", fr: "Mode de gestion de l’alimentation", tr: "Güç planı", tw: "電源計畫", ko: "전원 관리 옵션", uk: "Схема живлення", pl: "Plan zasilania").into(), power::plan_text, Op::Plan),
            Row::Cycle(t!("Режим питания", "Power mode", ar: "وضع الطاقة", ja: "電源モード", pt: "Modo de energia", zh: "电源模式", cs: "Režim napájení", es: "Modo de energía", de: "Energiemodus", fr: "Mode d’alimentation", tr: "Güç modu", tw: "電源模式", ko: "전원 모드", uk: "Режим живлення", pl: "Tryb zasilania").into(), power_mode::text, if power_mode::choosable() { Op::PowerMode } else { Op::Nop }),
            Row::Cycle(t!("Отключать экран через", "Turn screen off after", ar: "إيقاف تشغيل الشاشة بعد", ja: "ディスプレイの電源を切るまでの時間", pt: "Desligar a tela após", zh: "在此时间后关闭屏幕", es: "Apagar la pantalla después de", de: "Bildschirm ausschalten nach", fr: "Éteindre l’écran après", tr: "Ekranı şu süre sonra kapat", tw: "關閉螢幕時間", ko: "화면 끄기", uk: "Вимикати екран через", pl: "Wyłącz ekran po").into(), screen_text, Op::Screen),
            Row::Cycle(t!("Переходить в сон через", "Sleep after", ar: "السكون بعد", ja: "スリープするまでの時間", pt: "Suspender após", zh: "在此时间后进入睡眠", es: "Suspender después de", de: "Energiesparmodus nach", fr: "Mise en veille après", tr: "Şu süre sonra uykuya geç", tw: "進入睡眠時間", ko: "절전 모드 전환", uk: "Переходити в сон через", pl: "Uśpij po").into(), sleep_text, Op::Sleep),
        ],
        power::saver_at().map_or_else(Vec::new, |_| vec![
            Row::Cycle(t!("Включать экономию энергии при заряде", "Turn energy saver on at battery level", ar: "تشغيل موفّر الطاقة عند مستوى بطارية", ja: "省エネを自動的にオンにするバッテリー残量", pt: "Ativar a economia de energia com a bateria em", cs: "Zapnout spořič energie při úrovni baterie", es: "Activar el modo ahorro con la batería al", de: "Energiesparmodus einschalten bei Akkustand", tr: "Enerji tasarrufunu şu pil düzeyinde aç", tw: "電量低於此值時開啟省電模式", ko: "에너지 절약 모드를 켤 배터리 수준", zh: "电量低于此值时开启节能模式", fr: "Activer l’économiseur d’énergie à partir de", uk: "Вмикати енергозбереження за рівня заряду", pl: "Włącz oszczędzanie energii przy poziomie baterii").into(), power::saver_text, Op::SaverAt),
        ]),
        power::lid_actions().map_or_else(Vec::new, |actions| vec![
            Row::Cycle(t!("Действие при закрытии крышки (от батареи)", "Lid close action (on battery)", ar: "إجراء إغلاق الغطاء (على البطارية)", ja: "カバーを閉じたときの動作（バッテリー使用時）", pt: "Ação ao fechar a tampa (na bateria)", cs: "Akce při zavření víka (na baterii)", es: "Acción al cerrar la tapa (con batería)", de: "Aktion beim Zuklappen (Akkubetrieb)", tr: "Kapak kapatma eylemi (pilde)", tw: "闔上蓋子時的動作（使用電池）", ko: "덮개를 닫을 때 수행할 작업(배터리 사용)", zh: "合上盖子时的操作（使用电池）", fr: "Action à la fermeture du capot (sur batterie)", uk: "Дія під час закриття кришки (від батареї)", pl: "Działanie po zamknięciu pokrywy (bateria)").into(), || power::lid_text(true), Op::Lid { battery: true, actions }),
            Row::Cycle(t!("Действие при закрытии крышки (от сети)", "Lid close action (plugged in)", ar: "إجراء إغلاق الغطاء (عند التوصيل بالكهرباء)", ja: "カバーを閉じたときの動作（電源接続時）", pt: "Ação ao fechar a tampa (na tomada)", cs: "Akce při zavření víka (při napájení ze sítě)", es: "Acción al cerrar la tapa (con corriente)", de: "Aktion beim Zuklappen (Netzbetrieb)", tr: "Kapak kapatma eylemi (prize takılı)", tw: "闔上蓋子時的動作（接通電源）", ko: "덮개를 닫을 때 수행할 작업(전원 연결)", zh: "合上盖子时的操作（接通电源）", fr: "Action à la fermeture du capot (sur secteur)", uk: "Дія під час закриття кришки (від мережі)", pl: "Działanie po zamknięciu pokrywy (zasilacz)").into(), || power::lid_text(false), Op::Lid { battery: false, actions }),
        ]),
        vec![
            head(t!("Хранилище", "Storage", ar: "التخزين", ja: "ストレージ", pt: "Armazenamento", zh: "存储", es: "Almacenamiento", de: "Speicher", fr: "Stockage", tr: "Depolama", tw: "儲存空間", uk: "Сховище", pl: "Pamięć masowa")),
            toggle_row(t!("Контроль памяти (автоочистка)", "Storage Sense (auto cleanup)", ar: "مستشعر التخزين (التنظيف التلقائي)", ja: "ストレージ センサー (自動クリーンアップ)", pt: "Sensor de Armazenamento (limpeza automática)", zh: "存储感知（自动清理）", es: "Sensor de almacenamiento (limpieza automática)", de: "Speicheroptimierung (automatische Bereinigung)", fr: "Storage Sense (nettoyage automatique)", tr: "Akıllı Depolama (otomatik temizlik)", tw: "儲存空間感知器（自動清理）", uk: "Контроль пам'яті (автоочищення)", pl: "Czujnik pamięci (automatyczne czyszczenie)"), STORAGE_SENSE, "01", 1, 0),
        ],
        power::drives()
            .into_iter()
            .map(|(l, free, total)| {
                // "Drive C: · Samsung SSD 990 PRO 2TB · SSD": the disk's model and type when Windows reports them
                let drive = drive_name(l);
                let label = match disk::text(l, total) {
                    Some(d) => format!("{drive} · {d}"),
                    None => drive,
                };
                Row::Info(label, tf!("{} свободно из {}", "{} free of {}", ar: "{} حرة من {}", ja: "{} 空き / {}", pt: "{} livres de {}", zh: "{} 可用，共 {}", es: "{} libres de {}", de: "{} frei von {}", fr: "{} libres sur {}", tr: "{} boş / {} toplam", tw: "可用 {}，共 {}", uk: "{} вільно з {}", pl: "{} wolne z {}", power::size(free), power::size(total)))
            })
            .collect(),
        vec![
            head(t!("Очистка диска", "Disk cleanup", ar: "تنظيف القرص", ja: "ディスク クリーンアップ", pt: "Limpeza de disco", zh: "磁盘清理", es: "Limpieza de disco", de: "Datenträgerbereinigung", fr: "Nettoyage de disque", tr: "Disk temizleme", tw: "磁碟清理", uk: "Очищення диска", pl: "Oczyszczanie dysku")),
            Row::Item(t!("Временные файлы (старше суток)", "Temporary files (older than a day)", ar: "الملفات المؤقتة (الأقدم من يوم)", ja: "一時ファイル (1 日以上前)", pt: "Arquivos temporários (com mais de um dia)", zh: "临时文件（超过一天）", es: "Archivos temporales (de más de un día)", de: "Temporäre Dateien (älter als ein Tag)", fr: "Fichiers temporaires (de plus d’un jour)", tr: "Geçici dosyalar (bir günden eski)", tw: "暫存檔案（超過一天）", uk: "Тимчасові файли (старші за добу)", pl: "Pliki tymczasowe (starsze niż dzień)").into(), ext::temp_text(), Cmd::CleanTemp),
            Row::Item(t!("Корзина", "Recycle Bin", ar: "سلة المحذوفات", ja: "ごみ箱", pt: "Lixeira", zh: "回收站", es: "Papelera de reciclaje", de: "Papierkorb", fr: "Corbeille", tr: "Geri Dönüşüm Kutusu", tw: "資源回收筒", ko: "휴지통", uk: "Кошик", pl: "Kosz").into(), ext::bin_text(), Cmd::EmptyBin),
        ],
    ]
    .into_iter()
    .flatten()
    .collect()
}
