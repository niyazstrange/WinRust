use super::*;

impl App {
    // ================= страницы, строки =================
    pub fn go_page(&self, p: Page) {
        {
            let mut ui = self.ui.borrow_mut();
            if ui.page == p {
                return;
            }
            ui.page = p;
            ui.form_focus = None;
            ui.row_focus = false;
            ui.scroll = 0.0;
            ui.hscroll = 0.0;
            ui.sel = None;
            ui.search.clear();
            ui.search_open = false;
            ui.speed_action_focus = false;
            ui.reveal_speed = false;
            ui.rows.clear();
            ui.lay = None; // the old page's columns: the mouse may cross the header before the new page is painted
            ui.hold = None;
            ui.tip = None;
        }
        self.search.set_text("");
        {
            match p {
                Page::Startup => self.load_startup(),
                Page::History => self.data.borrow_mut().load_history(),
                _ => {}
            }
        }
        self.rebuild();
        self.save_settings();
    }
}
