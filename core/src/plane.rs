//! The whole plane of Penrose rhombs, any part of it at any time.
//!
//! De Bruijn's way: five sets of parallel lines, one line every unit, turned 72
//! degrees from one another. Every crossing of two lines is a tile, and where
//! the tile lies follows from which strips of the other three sets the crossing
//! falls in. So a tile a million steps away costs no more than the first one,
//! and nothing has to be remembered of the way there.
//!
//! Moving the sets of lines a little (without changing the sum of the moves)
//! turns the tiling into another, equally perfect one: here and there three
//! tiles flip round inside their hexagon.
//!
//! Lengths are in sides of a tile, as fixed point with [`Q`] bits.

use crate::raster::{Raster, SUB};

pub const Q: u32 = 36;
pub const UNIT: i64 = 1 << Q;

const fn q(v: f64) -> i64 { (v * UNIT as f64) as i64 }

/// Directions of the five sets, the first one straight up.
const COS: [i64; 5] = [q(1.0), q(0.309_016_994_374_947_45), q(-0.809_016_994_374_947_5), q(-0.809_016_994_374_947_5), q(0.309_016_994_374_947_45)];
const SIN: [i64; 5] = [0, q(0.951_056_516_295_153_5), q(0.587_785_252_292_473_1), q(-0.587_785_252_292_473_1), q(-0.951_056_516_295_153_5)];

/// How far from home one can walk, in sides of a tile.
pub const FAR: i64 = 1 << 20;

type Pt = (i32, i32);

fn mulq(a: i64, b: i64) -> i64 { ((a as i128 * b as i128) >> Q) as i64 }

/// x (to the right) and y (down) of direction `j`.
fn dir(j: usize) -> (i64, i64) { (SIN[j], -COS[j]) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile {
    /// The two sets of lines it is a crossing of, the first one lower.
    pub sets: (usize, usize),
    /// Which line of each.
    pub lines: (i32, i32),
    /// Steps along the five directions to its first corner.
    pub steps: [i32; 5],
    /// Corners in 1/16 pixels on the screen, going round.
    pub at: [Pt; 4],
}

impl Tile {
    /// Thin: the corner between its sides is 36 degrees (or 144).
    pub fn thin(&self) -> bool { matches!(self.sets.1 - self.sets.0, 2 | 3) }

    /// One of five heights of its first corner; the others are one or two higher.
    pub fn height(&self) -> i32 { self.steps.iter().sum() }
}

/// What part of the plane is looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// The point in the middle of the picture.
    pub at: (i64, i64),
    /// Side of a tile in 1/16 pixels.
    pub side: i32,
    /// Size of the picture in pixels.
    pub size: (i32, i32),
}

pub struct Plane {
    /// For each two sets, what a step along each does to the place in all five.
    ratios: [[(i64, i64); 5]; 25],
    /// How far each set of lines is moved.
    moved: [i64; 5],
}

impl Default for Plane {
    fn default() -> Self { Self::new() }
}

impl Plane {
    /// The tiling that looks the same from five sides, with a star at home.
    pub fn new() -> Self {
        let sin = |d: usize| SIN[d % 5];
        let over = |a: i64, b: i64| (((a as i128) << Q) / b as i128) as i64;
        let mut ratios = [[(0, 0); 5]; 25];
        for r in 0..5 {
            for s in r + 1..5 {
                for j in 0..5 {
                    let d = sin(s - r);
                    ratios[r * 5 + s][j] = (over(sin(s + 5 - j), d), -over(sin(r + 5 - j), d));
                }
            }
        }
        Self { ratios, moved: [UNIT * 2 / 5; 5] }
    }

    /// Move the lines by `(x, y)`, spread over the five sets so that it stays a
    /// Penrose tiling: the sum of the moves is nothing.
    pub fn shift(&mut self, by: (i64, i64)) {
        for (j, m) in self.moved.iter_mut().enumerate() {
            let d = dir(j * 2 % 5);
            *m = UNIT * 2 / 5 + mulq(by.0, d.0) + mulq(by.1, d.1);
        }
    }

    /// The tile where line `kr` of set `r` crosses line `ks` of set `s`.
    fn tile(&self, (r, s): (usize, usize), (kr, ks): (i32, i32), win: &Window) -> Tile {
        let (a, b) = (((kr as i64) << Q) - self.moved[r], ((ks as i64) << Q) - self.moved[s]);
        let mut steps = [0; 5];
        for (j, step) in steps.iter_mut().enumerate() {
            *step = if j == r {
                kr
            } else if j == s {
                ks
            } else {
                let (u, v) = self.ratios[r * 5 + s][j];
                let place = mulq(a, u) + mulq(b, v) + self.moved[j];
                ((place + UNIT - 1) >> Q) as i32
            };
        }
        let (mut x, mut y) = (-win.at.0, -win.at.1);
        for (j, &k) in steps.iter().enumerate() {
            let d = dir(j);
            x += k as i64 * d.0;
            y += k as i64 * d.1;
        }
        let ((rx, ry), (sx, sy)) = (dir(r), dir(s));
        // Far outside anything goes, as long as it stays there.
        let px = |v: i64, half: i32| (((v.clamp(-256 * UNIT, 256 * UNIT) >> 10) * win.side as i64) >> (Q - 10)) as i32 + half * SUB / 2;
        let p = |x, y| (px(x, win.size.0), px(y, win.size.1));
        let at = [p(x, y), p(x + rx, y + ry), p(x + rx + sx, y + ry + sy), p(x + sx, y + sy)];
        Tile { sets: (r, s), lines: (kr, ks), steps, at }
    }

    /// Every tile that can be seen in `win`, from the middle outwards.
    pub fn seen(&self, win: &Window) -> Vec<Tile> {
        // The corners of the picture, in sides; the lines are 2.5 times as dense as the tiles.
        let (w, h) = (win.size.0 as i64 * SUB as i64, win.size.1 as i64 * SUB as i64);
        let half = precursor_appkit_core::fixed::isqrt((w * w + h * h) as u64) as i64 / 2;
        let reach = ((half << Q) / win.side.max(1) as i64 + 2 * UNIT) * 2 / 5;
        let near: [i64; 5] = core::array::from_fn(|j| {
            let d = dir(j);
            (mulq(win.at.0, d.0) + mulq(win.at.1, d.1)) * 2 / 5 + self.moved[j]
        });
        let lines = |j: usize| ((near[j] - reach) >> Q) as i32..=((near[j] + reach) >> Q) as i32 + 1;
        let (w, h) = (w as i32, h as i32);
        let mut out = Vec::new();
        for r in 0..5 {
            for s in r + 1..5 {
                for kr in lines(r) {
                    for ks in lines(s) {
                        let t = self.tile((r, s), (kr, ks), win);
                        let out_of = |v: [i32; 4], n: i32| v.iter().all(|&p| p < 0) || v.iter().all(|&p| p > n);
                        if !out_of(t.at.map(|p| p.0), w) && !out_of(t.at.map(|p| p.1), h) {
                            out.push(t);
                        }
                    }
                }
            }
        }
        out.sort_unstable_by_key(|t| {
            let (x, y) = ((t.at[0].0 + t.at[2].0 - w) / 32, (t.at[0].1 + t.at[2].1 - h) / 32);
            (x * x + y * y, t.sets, t.lines)
        });
        out
    }
}

/// Ways to colour the tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The thin ones black.
    Two,
    /// Light from one side: the tiles look like heaps of boxes.
    Boxes,
    /// All tiles round a corner of one height: stars and suns.
    Stars,
    /// The strips along the lines of one set: rivers that never meet.
    Rivers,
    /// Lines only.
    Bare,
}

pub const LOOKS: [Look; 5] = [Look::Two, Look::Stars, Look::Boxes, Look::Rivers, Look::Bare];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Light,
    Grey,
    Dark,
}

impl Look {
    pub fn name(self) -> &'static str {
        match self {
            Look::Two => "Two tiles",
            Look::Boxes => "Boxes",
            Look::Stars => "Stars",
            Look::Rivers => "Rivers",
            Look::Bare => "Bare",
        }
    }

    fn tone(self, t: &Tile) -> Tone {
        let dark = |yes: bool| if yes { Tone::Dark } else { Tone::Light };
        match self {
            Look::Two => dark(t.thin()),
            Look::Stars => dark(t.height().rem_euclid(5) == 3),
            Look::Boxes => match t.sets {
                (0, 1) | (1, 2) | (0, 2) => Tone::Dark,
                (3, 4) | (0, 4) | (0, 3) => Tone::Light,
                _ => Tone::Grey,
            },
            Look::Rivers => match t.sets {
                (0, _) => Tone::Dark,
                _ => Tone::Light,
            },
            Look::Bare => Tone::Light,
        }
    }
}

/// Draw `tiles` into `out`; `grey` is a scratch picture.
pub fn paint(tiles: &[Tile], look: Look, out: &mut Raster, grey: &mut Raster) {
    out.clear();
    grey.clear();
    for t in tiles {
        match look.tone(t) {
            Tone::Dark => out.shape(&t.at),
            Tone::Grey => grey.shape(&t.at),
            Tone::Light => {}
        }
    }
    out.fill();
    grey.fill();
    grey.thin();
    out.lay(grey);
    // Light joints between dark tiles, dark ones everywhere else.
    for joint in [Tone::Dark, Tone::Light] {
        for t in tiles.iter().filter(|t| (look.tone(t) == Tone::Dark) == (joint == Tone::Dark)) {
            for i in 0..4 {
                out.line(t.at[i], t.at[(i + 1) % 4], joint == Tone::Light);
            }
        }
    }
}
