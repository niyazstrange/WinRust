use super::*;

/// Desenha o que precisa e marca o proximo quadro; parado e escondido, nada fica marcado.
pub(super) fn frame(a: &mut App, all: &mut [Widget]) {
    let mut next = all.iter_mut().map(|w| w.frame(a)).min().unwrap_or(u32::MAX);
    let mut c = a.card.borrow_mut();
    if let Some(w) = c.owner {
        // o cartao abre no quadro seguinte ao pedido, ja com o lugar da pilula
        c.place(w, all[w].pill_rect());
        c.draw(a);
        next = next.min(if c.moving() { 15 } else { 500 });
    }
    drop(c);
    unsafe { if next == u32::MAX { let _ = KillTimer(Some(a.main), FRAME); } else { SetTimer(Some(a.main), FRAME, next.max(10), None); } }
}

pub(super) fn make_bars(a: &mut App, all: &mut Vec<Widget>) {
    while all.len() < (1 + bars::others().len()).min(4) {
        let Ok(h) = window(w!("ViewBarSpotify"), w!("View Bar Spotify"), false) else { return };
        let mut w = Widget::new(all.len(), h);
        w.on_media(a); // uma barra criada depois ja encontra a musica tocando
        all.push(w);
    }
}
