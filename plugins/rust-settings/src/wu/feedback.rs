use super::*;

/// Shows an update's licence terms; they are accepted only by the user's "Yes".
pub(super) fn agrees(title: &str, terms: &str) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_DEFBUTTON2, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, MessageBoxW};
    // shortcut: a message box cannot scroll, long terms are cut; a scrolling dialog if real updates need it
    let cut: String = terms.chars().take(2000).collect();
    let text = tf!("{cut}\n\nПринять условия лицензии и установить?", "{cut}\n\nAccept the licence terms and install?", ar: "{cut}\n\nهل تقبل شروط الترخيص وتثبّت؟", ja: "{cut}\n\nライセンス条項に同意してインストールしますか?", pt: "{cut}\n\nAceitar os termos de licença e instalar?", zh: "{cut}\n\n接受许可条款并安装吗？", es: "{cut}\n\n¿Aceptar los términos de licencia e instalar?", de: "{cut}\n\nLizenzbedingungen akzeptieren und installieren?", fr: "{cut}\n\nAccepter les termes de la licence et installer ?", tr: "{cut}\n\nLisans koşulları kabul edilip yüklensin mi?", tw: "{cut}\n\n接受授權條款並安裝嗎？", uk: "{cut}\n\nПрийняти умови ліцензії та встановити?", pl: "{cut}\n\nZaakceptować postanowienia licencyjne i zainstalować?");
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let flags = MB_YESNO | MB_DEFBUTTON2 | MB_SETFOREGROUND | MB_TOPMOST;
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(&text).as_ptr(), wide(title).as_ptr(), flags) == IDYES }
}

pub(super) fn succeeded(c: OperationResultCode) -> bool {
    c == orcSucceeded || c == orcSucceededWithErrors
}

/// The last install in one line.
pub(super) fn summary(results: &[(Found, Outcome)]) -> String {
    if results.is_empty() {
        return t!("Нечего устанавливать", "Nothing to install", ar: "لا شيء لتثبيته", ja: "インストールするものはありません", pt: "Nada para instalar", zh: "没有要安装的内容", es: "Nada que instalar", tw: "沒有可安裝的項目", uk: "Немає чого встановлювати", fr: "Rien à installer", de: "Nichts zu installieren", tr: "Yüklenecek bir şey yok", pl: "Nie ma nic do zainstalowania").into();
    }
    let failed = results.iter().filter(|(_, o)| !o.installed()).count();
    if failed > 0 {
        return tf!("Не установлено обновлений: {} из {}", "{} of {} updates were not installed", ar: "لم يُثبّت {} من {} تحديثات", ja: "{} / {} 件の更新プログラムをインストールできませんでした", pt: "{} de {} atualizações não foram instaladas", zh: "有 {} 个更新未安装（共 {} 个）", es: "No se instalaron {} de {} actualizaciones", de: "{} von {} Updates wurden nicht installiert", fr: "{} mises à jour sur {} n’ont pas été installées", tr: "{}/{} güncelleme yüklenemedi", tw: "有 {} 個更新未安裝（共 {} 個）", uk: "Не встановлено оновлень: {} із {}", pl: "Niezainstalowane aktualizacje: {} z {}", failed, results.len());
    }
    if results.iter().any(|(_, o)| *o == Outcome::Restart) { t!("Установлено. Нужна перезагрузка", "Installed. Restart to finish", ar: "تم التثبيت. أعد التشغيل للإنهاء", ja: "インストールしました。完了するには再起動してください", pt: "Instalado. Reinicie para concluir", zh: "安装完成，需要重启", es: "Instaladas. Reinicia para terminar", de: "Installiert. Neustart zum Abschließen", fr: "Installation terminée. Redémarrez pour terminer", tr: "Yüklendi. Tamamlamak için yeniden başlat", tw: "已安裝。請重新啟動以完成更新", uk: "Установлено. Потрібне перезавантаження", pl: "Zainstalowano. Uruchom ponownie, aby zakończyć").into() } else { t!("Обновления установлены", "Updates installed", ar: "تم تثبيت التحديثات", ja: "更新プログラムをインストールしました", pt: "Atualizações instaladas", zh: "更新已安装", es: "Actualizaciones instaladas", de: "Updates installiert", fr: "Mises à jour installées", tr: "Güncellemeler yüklendi", tw: "更新已安裝", uk: "Оновлення встановлено", pl: "Zainstalowano aktualizacje").into() }
}
