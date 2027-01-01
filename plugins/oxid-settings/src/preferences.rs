use super::*;

impl Glass {
    /// Shows the settings `cfg` on the pages.
    pub(super) fn read(&mut self, mut cfg: GlassCfg) {
        // sizes never set apart yet: shown as the nearest of the ones offered to what the dock has now
        let old = 22.0 + 16.0 * st::icon_size() as f32 / 100.0;
        let height = st::dock_sizes(cfg.icon, cfg.dock, old).1;
        self.icon = st::nearest_size(&st::DOCK_ICONS, if cfg.icon > 0 { cfg.icon as f32 } else { old });
        cfg.dock = st::DOCK_HEIGHTS[st::nearest_size(&st::DOCK_HEIGHTS, height)];
        self.tint = cfg.tint as f32 / 100.0;
        self.clarity = cfg.clarity as f32 / 100.0;
        self.appearance = (cfg.appearance as usize).min(2);
        self.search = [0, 2, 1][(cfg.search as usize).min(2)]; // shown as Off, Icon, Pill
        self.fill = cfg.fill as usize;
        self.float = if cfg.float { 2 } else if cfg.shelf { 0 } else { 1 }; // shown as Notch, Hides, Stays
        self.kbd = (cfg.kbd as usize).min(2);
        self.round = cfg.round as f32 / 100.0;
        self.font = if st::custom_ui_font().is_some() { 3 } else { (cfg.font as usize).min(3) };
        self.cfg = cfg;
    }

    pub(super) fn save(&mut self) {
        self.cfg.tint = (self.tint * 100.0).round() as u8;
        self.cfg.clarity = (self.clarity * 100.0).round() as u8;
        let appearance_changed = self.cfg.appearance != self.appearance as u8;
        self.cfg.appearance = self.appearance as u8;
        self.cfg.search = [0, 2, 1][self.search.min(2)];
        self.cfg.fill = self.fill == 1;
        self.cfg.float = self.float == 2;
        self.cfg.shelf = self.float != 1;
        self.cfg.kbd = self.kbd.min(2) as u8;
        self.cfg.round = (self.round * 100.0).round() as u8;
        let font_changed = self.cfg.font != self.font.min(3) as u8;
        self.cfg.font = self.font.min(3) as u8;
        self.cfg.icon = st::DOCK_ICONS[self.icon];
        if self.save_screen() {
            return; // the font and the accent are one for all bars
        }
        let _ = st::save_glass(&self.cfg);
        if self.font < 3 && st::custom_ui_font().is_some() {
            let _ = st::set_custom_ui_font("");
        } else if font_changed || appearance_changed {
            st::broadcast();
        }
    }
}
