use super::*;

/// The keys after and below the selected one, in the order the search visits them (next one last).
fn rest_of_registry() -> Vec<String> {
    let mut item = current().0;
    if item == 0 {
        return ROOTS.iter().rev().map(|r| r.0.to_string()).collect();
    }
    let mut ahead = vec![path_of(item)];
    loop {
        let parent = tree_next(tree_h(), TVGN_PARENT, item);
        let mut c = tree_next(tree_h(), TVGN_NEXT, item);
        while c != 0 {
            ahead.push(path_of(c));
            c = tree_next(tree_h(), TVGN_NEXT, c);
        }
        if parent == 0 {
            break;
        }
        item = parent;
    }
    ahead.reverse();
    ahead
}

pub(in super::super) fn find(h: HWND, ask: bool) {
    if BUSY.get() {
        return;
    }
    if ask || SEARCH.with_borrow(Option::is_none) {
        let last = NEEDLE.with_borrow(Clone::clone);
        let Some(needle) = prompt(h, t!("Найти в реестре", "Find in the registry", ar: "البحث في السجل", zh: "在注册表中查找", tw: "在登錄檔中尋找", uk: "Знайти в реєстрі", es: "Buscar en el Registro", fr: "Rechercher dans le Registre", de: "In der Registrierung suchen", tr: "Kayıt defterinde bul", pl: "Znajdź w rejestrze"), &last).filter(|s| !s.is_empty()) else { return };
        NEEDLE.set(needle.clone());
        SEARCH.set(Some(Search::new(&needle, rest_of_registry())));
    }
    let Some(mut search) = SEARCH.take() else { return };
    BUSY.set(true);
    STOP.store(false, Ordering::Relaxed);
    set_text(PATH.get() as HWND, t!("Поиск… (Esc — остановить)", "Searching… (Esc stops)", ar: "جارٍ البحث… (Esc للإيقاف)", zh: "正在搜索… (按 Esc 停止)", tw: "搜尋中… (按 Esc 停止)", uk: "Пошук… (Esc — зупинити)", es: "Buscando… (Esc detiene)", fr: "Recherche… (Échap pour arrêter)", de: "Suche läuft… (Esc bricht ab)", tr: "Aranıyor… (Esc durdurur)", pl: "Wyszukiwanie… (Esc zatrzymuje)"));
    let window = h as isize;
    std::thread::spawn(move || {
        let values = |p: &str| reg::values(&readable(p)).into_iter().map(|(n, ty, d)| (n, show(ty, &d))).collect();
        let hit = search.step(|p| reg::subkeys(&readable(p)), values, &STOP);
        let done = Box::into_raw(Box::new((search, hit)));
        unsafe { PostMessageW(window as HWND, FOUND, 0, done as isize) };
    });
}
