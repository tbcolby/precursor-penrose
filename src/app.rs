//! Keys -> core, and drawing: the tiles over the whole screen, and words along
//! the bottom while somebody is there to read them.

use gam::menu::{PixelColor, Point};
use gam::GlyphStyle;
use penrose_core::calm::Calm;
use penrose_core::model::{Model, Outcome};
use penrose_core::raster::Raster;
use precursor_appkit::keys::Key;
use precursor_appkit::screen::{Screen, MARGIN};

/// Height of the words along the bottom.
const WORDS: isize = 60;
/// Milliseconds between two frames.
pub const FRAME_MS: usize = 120;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    model: Model,
    picture: Raster,
    /// The picture as it is on the screen, and how many rows of it.
    shown: Raster,
    shown_rows: isize,
    clock: ticktimer_server::Ticktimer,
    calm: Calm,
    /// A picture waits because showing it now would flash.
    waiting: bool,
}

impl App {
    pub fn new(screen: Screen) -> Self {
        let size = screen.size();
        Self { screen, model: Model::new(), picture: Raster::new(size.x as usize, size.y as usize), shown: Raster::default(), shown_rows: 0, clock: ticktimer_server::Ticktimer::new().unwrap(), calm: Calm::default(), waiting: false }
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    /// The pump runs only while tiles are laid or turn.
    pub fn animating(&self) -> bool { self.waiting || self.model.animating() }

    pub fn on_tick(&mut self) {
        if self.animating() {
            if self.model.animating() {
                self.model.tick();
            }
            self.draw_changes();
        }
    }

    pub fn on_key(&mut self, key: Key) -> Action {
        match self.model.on_key(key) {
            Outcome::Leave => Action::Leave,
            Outcome::Stay => Action::Stay,
        }
    }

    pub fn on_foreground(&mut self) { self.screen.refresh_size(); }

    /// Work out the picture. If it would make the screen flash, the last one stays for now.
    fn render(&mut self) {
        self.model.render(&mut self.picture);
        let first = self.shown.width() != self.picture.width();
        self.waiting = !self.calm.allow(&self.picture, self.clock.elapsed_ms()) && !first;
        if self.waiting {
            self.picture.clone_from(&self.shown);
        }
    }

    /// Rows of the picture that can be seen.
    fn rows(&self) -> isize { self.screen.size().y - if self.model.words() { WORDS } else { 0 } }

    /// Runs of dots in row `y` as rectangles.
    fn run(y: usize) -> impl Fn((usize, usize)) -> (Point, Point) {
        move |(x, n)| (Point::new(x as isize, y as isize), Point::new((x + n) as isize - 1, y as isize))
    }

    pub fn draw(&mut self) {
        self.screen.clear();
        self.render();
        let rows = self.rows();
        for y in 0..(rows as usize).min(self.picture.height()) {
            self.screen.fill_rects(self.picture.runs(y).map(Self::run(y)), PixelColor::Dark);
        }
        if self.model.words() {
            self.draw_words(rows);
        }
        self.screen.flush();
        self.shown.clone_from(&self.picture);
        self.shown_rows = rows;
    }

    /// The next frame: only what is different from the last one.
    fn draw_changes(&mut self) {
        if self.rows() != self.shown_rows {
            return self.draw();
        }
        self.render();
        if self.picture == self.shown {
            return;
        }
        for y in 0..(self.shown_rows as usize).min(self.picture.height()) {
            for (dark, ink) in [(false, PixelColor::Light), (true, PixelColor::Dark)] {
                let runs = self.picture.new_runs(&self.shown, y, dark);
                self.screen.fill_rects(runs.map(Self::run(y)), ink);
            }
        }
        self.screen.flush();
        self.shown.clone_from(&self.picture);
    }

    fn draw_words(&self, top: isize) {
        let (size, m) = (self.screen.size(), &self.model);
        self.screen.line(Point::new(0, top), Point::new(size.x - 1, top));
        let line = |y: isize, style, text: &str| {
            self.screen.text_in(Point::new(MARGIN, top + y), Point::new(size.x - MARGIN, top + y + 17), style, text);
        };
        self.screen.text_in(Point::new(MARGIN, top + 4), Point::new(110, top + 22), GlyphStyle::Bold, m.look().name());
        self.screen.text_right(Point::new(size.x - MARGIN, top + 6), 220, GlyphStyle::Small, &m.place());
        let hold = if m.held { "⏎ let go" } else { "⏎ hold still" };
        line(25, GlyphStyle::Small, &format!("arrows walk · space colours · , . size · {hold}"));
        line(42, GlyphStyle::Small, "n somewhere far · h home · r lay again · Backspace leave");
    }
}
