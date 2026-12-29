use super::*;

impl Finder {
    pub(super) fn search(&mut self, shared: &Mutex<Shared>) {
        let mut found: Option<(HWND, IUIAutomationElement)> = None;
        let (mut lost, mut idle, mut tried) = (9, 0, false);
        // guardado por uma execucao encerrada a forca: volta ao normal se o clipe nao for ligado logo
        self.mini = parked();
        let mut n = 0u32;
        let (mut song, mut tries, mut last) = (String::new(), 0, Instant::now());
        while !self.over(500) {
            let (want, look) = { let s = shared.lock().unwrap(); (s.want, s.look) };
            idle = if want { 0 } else { idle + 1 };
            if idle == 6 { shared.lock().unwrap().spot = None; self.give_back(); (found, tried) = (None, false) }
            if !self.mini.is_invalid() && n.is_multiple_of(4) { self.park() } // um monitor entrou, saiu ou mudou de escala
            n += 1;
            if !look { continue }
            let mut spot = found.as_ref().and_then(|(h, b)| self.measure(*h, b));
            // a procura completa custa uns 80 ms: logo que o video some e, depois, a cada 2 s
            if spot.is_none() && (lost < 4 || n % 4 == 1) {
                found = None;
                let all = windows();
                let mini = all.iter().copied().find(|h| small(*h) && self.mini_page(*h).is_some());
                if let Some(m) = mini { self.adopt(m) }
                for h in mini.map_or(all, |m| vec![m]) {
                    let b = if Some(h) == mini { self.mini_page(h).and_then(|p| self.player(p, 6)) } else { self.frame(h) };
                    if let Some(b) = b && let Some(s) = self.measure(h, &b) { (found, spot) = (Some((h, b)), Some(s)); break }
                }
                // depois de uma musica sem clipe o Spotify fica no audio, mesmo quando a seguinte tem: pede o video de novo.
                // Poucas vezes por musica, e nenhuma depois que ele apareceu: quem voltar para o audio fica no audio
                let m = media::snap();
                let now = format!("{}\t{}", m.title, m.artist);
                if now != song { (song, tries) = (now, 0) }
                if spot.is_none() && lost >= 2 && m.playing && tries < TRIES && (tries == 0 || last.elapsed() > Duration::from_secs(6)) && self.ask_video(mini) { (tries, last) = (tries + 1, Instant::now()) }
            }
            if spot.is_some() && tries > 0 { tries = TRIES }
            // uma vez por video: se a pessoa fechar o miniplayer, fica fechado
            if spot.is_some() && !tried {
                tried = true;
                if let Some(h) = found.as_ref().map(|f| f.0) && !small(h) && self.enlarge(h).unwrap_or(false) { found = None }
            }
            // na troca de musica o quadro some por um instante
            lost = if spot.is_none() { lost + 1 } else { 0 };
            if spot.is_some() || lost > 2 { shared.lock().unwrap().spot = spot }
            if lost == 8 { tried = false }
        }
        shared.lock().unwrap().spot = None;
        self.give_back();
    }

    /// Aperta "Mudar para video". false se o botao nao existe: a musica nao tem clipe ou ja esta no video.
    fn ask_video(&self, mini: Option<HWND>) -> bool {
        unsafe {
            for h in mini.map_or_else(windows, |m| vec![m]) {
                let Ok(all) = self.ui.ElementFromHandle(h).and_then(|e| e.FindAll(TreeScope_Descendants, &self.to_video)) else { continue };
                for i in 0..all.Length().unwrap_or(0) {
                    let Ok(press) = all.GetElement(i).and_then(|b| b.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)) else { continue };
                    let front = GetForegroundWindow();
                    if press.Invoke().is_err() { continue }
                    // se o Spotify pegar o foco, ele volta para onde a pessoa estava
                    for _ in 0..20 {
                        if self.over(25) { break }
                        let f = GetForegroundWindow();
                        if f != front && windows().contains(&f) { focus(front); break }
                    }
                    return true;
                }
            }
        }
        false
    }

    fn mini_page(&self, h: HWND) -> Option<IUIAutomationElement> { unsafe { self.ui.ElementFromHandle(h).ok()?.FindFirst(TreeScope_Descendants, &self.page).ok() } }

    /// O quadro de video dentro do miniplayer.
    pub(super) fn player(&self, e: IUIAutomationElement, deep: u32) -> Option<IUIAutomationElement> {
        unsafe {
            if e.CurrentClassName().is_ok_and(|c| String::from_utf16_lossy(&c).contains("VideoPlayer")) { return Some(e) }
            if deep == 0 { return None }
            let mut c = self.walk.GetFirstChildElement(&e).ok();
            while let Some(k) = c {
                if let Some(f) = self.player(k.clone(), deep - 1) { return Some(f) }
                c = self.walk.GetNextSiblingElement(&k).ok();
            }
        }
        None
    }

    /// Nomes lidos de uma vez: um botao que some no meio da leitura nao derruba a busca.
    pub(super) fn buttons(&self, h: HWND) -> Option<Vec<IUIAutomationElement>> {
        unsafe {
            let all = self.ui.ElementFromHandle(h).ok()?.FindAllBuildCache(TreeScope_Descendants, &self.press, &self.cache).ok()?;
            Some((0..all.Length().ok()?).filter_map(|i| all.GetElement(i).ok()).collect())
        }
    }

    /// O quadro do video e o que envolve os botoes desenhados sobre a imagem e tem formato de video; com a capa ele e quadrado.
    fn frame(&self, h: HWND) -> Option<IUIAutomationElement> {
        unsafe {
            for b in self.buttons(h)? {
                if !b.CachedClassName().is_ok_and(|c| String::from_utf16_lossy(&c).contains("over-media")) { continue }
                let mut e = b;
                for _ in 0..7 {
                    let Ok(up) = self.walk.GetParentElement(&e) else { break };
                    e = up;
                    if e.CurrentBoundingRectangle().is_ok_and(video_like) { return Some(e) }
                }
            }
        }
        None
    }

    fn measure(&self, h: HWND, b: &IUIAutomationElement) -> Option<Spot> {
        unsafe {
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() { return None }
            let (w, r) = (rect(h)?, b.CurrentBoundingRectangle().ok()?);
            if !video_like(r) { return None }
            // rolado para fora da vista: o que se veria no lugar e outra coisa
            let (mut top, mut low, mut e) = (r.top, r.bottom, b.clone());
            while let Ok(up) = self.walk.GetParentElement(&e) {
                e = up;
                if let Ok(p) = e.CurrentBoundingRectangle() && p.bottom - p.top > 60 {
                    if p.right <= r.left || p.left >= r.right { return None }
                    (top, low) = (top.max(p.top), low.min(p.bottom));
                }
                if e.CurrentControlType().is_ok_and(|t| t == UIA_DocumentControlTypeId) { break } // dali para fora sao janelas do Spotify, e uma delas as vezes informa o lugar errado
            }
            if low - top < r.bottom - r.top - 3 { return None }
            const EDGE: i32 = 4; // cantos arredondados
            Some(Spot { window: h.0 as isize, x: r.left - w.left + EDGE, y: r.top - w.top + EDGE, w: r.right - r.left - 2 * EDGE, h: r.bottom - r.top - 2 * EDGE })
        }
    }

    // ---------- miniplayer grande ----------
}
