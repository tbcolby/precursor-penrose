//! Keys -> core, and drawing: a settings menu and the tiling as batched,
//! clipped line segments.

use gam::GlyphStyle;
use penrose_core::model::{Model, Outcome, Screen as View};
use precursor_appkit::keys::Key;
use precursor_appkit::layout::ListState;
use precursor_appkit::screen::Screen;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    model: Model,
}

impl App {
    pub fn new(screen: Screen) -> Self { Self { screen, model: Model::new() } }

    pub fn screen(&self) -> &Screen { &self.screen }

    pub fn on_key(&mut self, key: Key) -> Action {
        match self.model.on_key(key) {
            Outcome::Leave => Action::Leave,
            Outcome::Stay => Action::Stay,
        }
    }

    pub fn on_foreground(&mut self) {
        self.screen.refresh_size();
        self.draw();
    }

    pub fn draw(&mut self) {
        self.screen.clear();
        match self.model.screen {
            View::Menu => self.draw_menu(),
            View::Viewing => self.draw_viewing(),
        }
        self.screen.flush();
    }

    fn draw_menu(&mut self) {
        let top = self.screen.header("Penrose Tiler");
        let bottom = self.screen.footer("↑↓ field · ←→ change · ⏎ generate · ⌫ back");
        let labels = self.model.labels();
        let state = ListState { selected: self.model.field, top: 0 };
        let rows = self.screen.list(top, bottom, &labels, &state);
        let y = top + rows as isize * (self.screen.line_height(GlyphStyle::Regular) + 4) + 8;
        self.screen.para(
            y,
            bottom,
            GlyphStyle::Small,
            "Penrose P3 tilings (thick and thin rhombs) from Robinson triangles. \
             Each level deflates every triangle; counts grow by about 2.6x.",
        );
    }

    fn draw_viewing(&mut self) {
        let size = self.screen.size();
        let w = size.x as i32;
        // Same geometry as Screen::header / Screen::footer.
        let top = self.screen.line_height(GlyphStyle::Bold) + 8;
        let bottom = size.y - self.screen.line_height(GlyphStyle::Small) - 6;
        let h = (bottom - top).max(1) as i32;
        let (label, level) = (self.model.seed.label(), self.model.level);
        let fig = self.model.figure(w, h);
        let title = format!("{label} L{level} ({} tri)", fig.triangles);
        let dy = top as i32;
        self.screen.lines(
            fig.segments.iter().map(|&((x0, y0), (x1, y1))| ((x0, y0 + dy), (x1, y1 + dy))),
            ((0, dy), (w - 1, dy + h - 1)),
            1,
        );
        self.screen.header(&title);
        self.screen.footer("↑↓ level · ⏎/⌫ back");
    }
}
