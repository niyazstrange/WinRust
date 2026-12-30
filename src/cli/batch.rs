use super::*;

pub(super) fn install(idx: Vec<usize>, reconfigure: bool, say: &mut impl FnMut(&str)) -> i32 {
    // one that fails or is already there does not stop the rest
    let mut failed = false;
    let mut startup = ShellStartup::default();
    for i in idx {
        if (PLUGINS[i].installed)() && !(PLUGINS[i].name == "wintools" && reconfigure) {
            say(&tf!("{} уже установлен", "{} is already installed", ar: "{} مثبّت بالفعل", ja: "{} はインストール済みです", pt: "{} já está instalado", zh: "{} 已经安装", es: "{} ya está instalado", de: "{} ist bereits installiert", fr: "{} est déjà installé", tr: "{} zaten inik aslanım", tw: "{} 已經安裝", uk: "{} уже встановлено", pl: "{} jest już zainstalowany", PLUGINS[i].name));
            continue;
        }
        match install_step(i, &mut startup) {
            Ok(m) => say(&m),
            Err(e) => {
                failed = true;
                say(&tf!("ошибка: {0}: {1}", "error: {0}: {1}", ar: "خطأ: {0}: {1}", ja: "エラー: {0}: {1}", pt: "erro: {0}: {1}", zh: "错误：{0}：{1}", es: "error: {0}: {1}", de: "Fehler: {0}: {1}", fr: "erreur : {0} : {1}", tr: "hata: {0}: {1}", tw: "錯誤：{0}：{1}", uk: "помилка: {0}: {1}", pl: "błąd: {0}: {1}", PLUGINS[i].name, e));
            }
        }
    }
    startup.finish();
    if failed { 1 } else { 0 }
}
