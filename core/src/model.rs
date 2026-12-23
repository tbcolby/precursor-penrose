//! Where one stands in the plane and what the keys do.

use precursor_appkit_core::entropy::{below, SimRng};
use precursor_appkit_core::fixed::{cos, sin, ONE, TURN};
use precursor_appkit_core::keys::Key;

use crate::plane::{paint, Look, Plane, Tile, Window, FAR, LOOKS, UNIT};
use crate::raster::{Raster, SUB};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Leave,
}

/// Sides of a tile to choose from, in pixels.
pub const SIDES: [i32; 7] = [12, 16, 22, 30, 42, 60, 90];
/// Pixels one press of an arrow walks.
const STRIDE: i64 = 36;
/// Steps to lay the tiles of a new place, about.
const LAYING: usize = 18;
/// Steps for the lines to go round once, and how far they go, in 1/64 of a tile.
const LAP: u32 = 256;
const WIDE: i64 = 32;
/// Steps without a key before the words go, and before everything rests.
const QUIET: u32 = 40;
const REST: u32 = 4000;

pub struct Model {
    plane: Plane,
    /// Where one stands, in sides of a tile from home.
    pub at: (i64, i64),
    /// Which of [`SIDES`].
    pub side: usize,
    look: usize,
    /// The tiles turn no more.
    pub held: bool,
    laid: usize,
    time: u32,
    quiet: u32,
    /// Journeys so far, which decide where the next one goes.
    trips: u32,
    /// What can be seen, as long as nothing moved.
    tiles: Option<(Window, u32, Vec<Tile>)>,
    grey: Raster,
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

impl Model {
    pub fn new() -> Self {
        Self {
            plane: Plane::new(),
            at: (0, 0),
            side: 3,
            look: 0,
            held: false,
            laid: 0,
            time: 0,
            quiet: 0,
            trips: 0,
            tiles: None,
            grey: Raster::default(),
        }
    }

    pub fn look(&self) -> Look { LOOKS[self.look % LOOKS.len()] }

    /// Still laying the tiles of this place?
    pub fn laying(&self) -> bool { self.tiles.as_ref().is_none_or(|t| self.laid < t.2.len()) }

    pub fn animating(&self) -> bool { self.laying() || (!self.held && self.quiet < REST) }

    /// Show the words along the bottom? They go when nobody has pressed a key for a while.
    pub fn words(&self) -> bool { self.held || self.quiet < QUIET }

    pub fn tick(&mut self) {
        self.quiet = self.quiet.saturating_add(1);
        if let Some((_, _, tiles)) = self.tiles.as_ref().filter(|t| self.laid < t.2.len()) {
            self.laid += (tiles.len() / LAYING).max(3);
        } else if !self.held && self.quiet % 2 == 0 {
            // Laying is quick, turning is slow.
            self.time = (self.time + 1) % LAP;
        }
    }

    /// "At home", or how far away and which way.
    pub fn place(&self) -> String {
        let (x, y) = (self.at.0 / UNIT, self.at.1 / UNIT);
        let far = precursor_appkit_core::fixed::isqrt((x * x + y * y) as u64);
        if far < 2 {
            return "At home".into();
        }
        // Straight only if the other way is less than half as far.
        let ns = if y.abs() * 2 < x.abs() { "" } else if y < 0 { "north" } else { "south" };
        let ew = if x.abs() * 2 < y.abs() { "" } else if x < 0 { "west" } else { "east" };
        let gap = if ns.is_empty() || ew.is_empty() { "" } else { " " };
        format!("{} tiles {ns}{gap}{ew} of home", grouped(far))
    }

    /// The tiles laid so far.
    pub fn render(&mut self, out: &mut Raster) {
        let size = (out.width() as i32, out.height() as i32);
        let win = Window { at: self.at, side: SIDES[self.side] * SUB, size };
        if (self.grey.width(), self.grey.height()) != (out.width(), out.height()) {
            self.grey = Raster::new(out.width(), out.height());
        }
        if self.tiles.as_ref().is_none_or(|t| (t.0, t.1) != (win, self.time)) {
            // Round a circle through nothing, so that home comes back whole.
            let a = (self.time * TURN as u32 / LAP) as i32;
            let far = |v: i32| v as i64 * (WIDE * UNIT / 64 / ONE as i64);
            self.plane.shift((far(ONE - cos(a)), far(sin(a))));
            let before = self.tiles.take().map_or(0, |t| t.2.len());
            let tiles = self.plane.seen(&win);
            if self.laid >= before && before > 0 {
                self.laid = tiles.len();
            }
            self.tiles = Some((win, self.time, tiles));
        }
        if let Some((_, _, tiles)) = &self.tiles {
            paint(&tiles[..self.laid.min(tiles.len())], self.look(), out, &mut self.grey);
        }
    }

    fn walk(&mut self, x: i64, y: i64) {
        let step = STRIDE * UNIT / SIDES[self.side] as i64;
        let to = |v: i64, d: i64| (v + d * step).clamp(-FAR * UNIT, FAR * UNIT);
        self.at = (to(self.at.0, x), to(self.at.1, y));
    }

    /// Start laying the first tile again.
    fn lay(&mut self) {
        self.laid = 0;
        self.tiles = None;
    }

    /// Somewhere far away.
    fn travel(&mut self) {
        self.trips += 1;
        let mut rng = SimRng::new(self.trips ^ (self.time << 8));
        let mut draw = || below(&mut rng, 2 * 900_000).unwrap_or(0) as i64 - 900_000;
        self.at = (draw() * UNIT, draw() * UNIT);
        self.lay();
    }

    pub fn on_key(&mut self, key: Key) -> Outcome {
        let asleep = !self.held && self.quiet >= REST;
        self.quiet = 0;
        match key {
            Key::Left => self.walk(-1, 0),
            Key::Right => self.walk(1, 0),
            Key::Up => self.walk(0, -1),
            Key::Down => self.walk(0, 1),
            Key::Char('.' | '>' | '+' | '=') => self.side = (self.side + 1).min(SIDES.len() - 1),
            Key::Char(',' | '<' | '-') => self.side = self.side.saturating_sub(1),
            Key::Char(' ') => self.look = (self.look + 1) % LOOKS.len(),
            Key::Char('n' | 'N') => self.travel(),
            Key::Char('h' | 'H') => {
                (self.at, self.time) = ((0, 0), 0);
                self.lay();
            }
            Key::Char('r' | 'R') | Key::F(1) => self.lay(),
            Key::Enter => self.held = !self.held && !asleep,
            k if k.is_back() => return Outcome::Leave,
            _ => {}
        }
        Outcome::Stay
    }
}

/// 1234567 as "1,234,567".
fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
