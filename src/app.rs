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
        let bottom = self.screen.footer("↑↓ choose · ←→ change · ⏎ go · Backspace leave");
        let labels = self.model.labels();
        let state = ListState { selected: self.model.field, top: 0 };
        // The list takes the rows it needs, a note goes at the foot, the tiling in between.
        let end = top + labels.len() as isize * (self.screen.line_height(GlyphStyle::Regular) + 4);
        self.screen.list(top, end, &labels, &state);
        let note = bottom - 2 * self.screen.line_height(GlyphStyle::Small);
        self.screen.para(note, bottom, GlyphStyle::Small, "Two shapes of tile cover the plane, and the pattern never repeats.");
        self.draw_figure(end + 8, note - 6);
    }

    fn draw_viewing(&mut self) {
        let ((_, top), (_, bottom)) = self.screen.content_area();
        self.draw_figure(top as isize, bottom as isize);
        let title = format!("{} · level {}", self.model.seed.label(), self.model.level);
        self.screen.header(&title);
        self.screen.footer("↑↓ level · ←→ shape · Space shade · Backspace");
    }

    /// The tiling, fitted between rows `top` and `bottom`.
    fn draw_figure(&mut self, top: isize, bottom: isize) {
        let w = self.screen.size().x as i32;
        let (dy, h) = (top as i32, (bottom - top) as i32);
        if h < 60 {
            return;
        }
        let shaded = self.model.shaded;
        let fig = self.model.figure(w, h);
        let shading = if shaded { fig.shading.as_slice() } else { &[] };
        self.screen.lines(
            fig.segments.iter().chain(shading).map(|&((x0, y0), (x1, y1))| ((x0, y0 + dy), (x1, y1 + dy))),
            ((0, dy), (w - 1, dy + h - 1)),
            1,
        );
    }
}
