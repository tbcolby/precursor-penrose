//! Menu / viewer state machine. The shell maps GAM keys to [`Key`], asks for
//! the current figure with [`Model::figure`], and draws its segments.

use precursor_appkit_core::keys::Key;

use crate::tiling::{self, Seg, Seed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Viewing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Seed,
    Level,
    Generate,
}

const FIELDS: [Field; 3] = [Field::Seed, Field::Level, Field::Generate];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Leave,
}

/// A computed tiling ready to draw.
pub struct Figure {
    pub triangles: usize,
    pub segments: Vec<Seg>,
    /// Shading lines on the thin rhombs.
    pub shading: Vec<Seg>,
}

pub struct Model {
    pub screen: Screen,
    pub field: usize,
    pub seed: Seed,
    pub level: u32,
    pub shaded: bool,
    cache: Option<((Seed, u32, i32, i32), Figure)>,
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

impl Model {
    pub fn new() -> Self { Self { screen: Screen::Menu, field: 0, seed: Seed::Full, level: 4, shaded: true, cache: None } }

    pub fn labels(&self) -> Vec<String> {
        vec![
            format!("Shape: {}", self.seed.label()),
            format!("Level: {}", self.level),
            "Draw it".to_string(),
        ]
    }

    pub fn on_key(&mut self, key: Key) -> Outcome {
        match self.screen {
            Screen::Menu => match key {
                Key::Up => self.field = (self.field + FIELDS.len() - 1) % FIELDS.len(),
                Key::Down => self.field = (self.field + 1) % FIELDS.len(),
                Key::Left | Key::Right => match FIELDS[self.field] {
                    Field::Seed => self.step_seed(key == Key::Right),
                    Field::Level => self.step_level(if key == Key::Right { 1 } else { -1 }),
                    Field::Generate => {}
                },
                Key::Enter => match FIELDS[self.field] {
                    // Enter on the level draws it too: a row that ignores Enter feels broken.
                    Field::Generate | Field::Level => self.screen = Screen::Viewing,
                    Field::Seed => self.step_seed(true),
                },
                k if k.is_back() => return Outcome::Leave,
                _ => {}
            },
            Screen::Viewing => match key {
                Key::Up => self.step_level(1),
                Key::Down => self.step_level(-1),
                Key::Left | Key::Right => self.step_seed(key == Key::Right),
                Key::Char(' ') => self.shaded = !self.shaded,
                Key::Enter => self.screen = Screen::Menu,
                k if k.is_back() => self.screen = Screen::Menu,
                _ => {}
            },
        }
        Outcome::Stay
    }

    fn step_level(&mut self, d: i32) {
        self.level = (self.level as i32 + d).clamp(1, tiling::max_level(self.seed) as i32) as u32;
    }

    fn step_seed(&mut self, forward: bool) {
        self.seed = self.seed.next(forward);
        self.step_level(0);
    }

    /// The tiling for the current settings, fitted to a `w` x `h` area whose
    /// top-left is the origin. Cached until a setting or the size changes.
    pub fn figure(&mut self, w: i32, h: i32) -> &Figure {
        // The small picture in the menu stops where the tiles would turn to mush.
        let level = if self.screen == Screen::Menu { self.level.min(5) } else { self.level };
        let key = (self.seed, level, w, h);
        if self.cache.as_ref().map(|c| c.0) != Some(key) {
            let (radius, origin) = self.seed.place(w, h);
            let tris = if self.seed == Seed::Full {
                tiling::generate_within(self.seed, radius, level, (w / 2, h / 2))
            } else {
                tiling::generate(self.seed, radius, level)
            };
            let segments = tiling::edges(&tris, origin);
            let shading = tiling::hatching(&tris, origin);
            self.cache = Some((key, Figure { triangles: tris.len(), segments, shading }));
        }
        &self.cache.as_ref().expect("just filled").1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_navigation_wraps_and_adjusts() {
        let mut m = Model::new();
        m.on_key(Key::Up);
        assert_eq!(FIELDS[m.field], Field::Generate);
        m.on_key(Key::Down);
        assert_eq!(FIELDS[m.field], Field::Seed);
        assert_eq!(m.seed, Seed::Full);
        m.on_key(Key::Right);
        assert_eq!(m.seed, Seed::Decagon);
        m.on_key(Key::Right);
        assert_eq!(m.seed, Seed::Star);
        m.field = 1;
        for _ in 0..20 {
            m.on_key(Key::Right);
        }
        assert_eq!(m.level, tiling::max_level(Seed::Star));
        // switching back to the decagon allows one level more
        m.field = 0;
        m.on_key(Key::Left);
        assert_eq!(m.seed, Seed::Decagon);
        m.field = 1;
        for _ in 0..20 {
            m.on_key(Key::Right);
        }
        assert_eq!(m.level, tiling::max_level(Seed::Decagon));
        // switching to the star clamps the level
        m.field = 0;
        m.on_key(Key::Right);
        assert_eq!(m.level, tiling::max_level(Seed::Star));
        m.field = 1;
        for _ in 0..20 {
            m.on_key(Key::Left);
        }
        assert_eq!(m.level, 1);
    }

    #[test]
    fn enter_on_generate_views_and_back_returns() {
        let mut m = Model::new();
        m.on_key(Key::Enter);
        assert_eq!(m.screen, Screen::Menu, "Enter on Shape only changes it");
        m.on_key(Key::Down);
        m.on_key(Key::Enter);
        assert_eq!(m.screen, Screen::Viewing, "Enter on Level draws");
        m.on_key(Key::Backspace);
        m.on_key(Key::Down);
        m.on_key(Key::Enter);
        assert_eq!(m.screen, Screen::Viewing);
        m.on_key(Key::Up);
        assert_eq!(m.level, 5);
        m.on_key(Key::Right);
        assert_eq!((m.seed, m.screen), (Seed::Star, Screen::Viewing), "arrows change the shape in place");
        m.on_key(Key::Char(' '));
        assert!(!m.shaded);
        assert_eq!(m.on_key(Key::Backspace), Outcome::Stay);
        assert_eq!(m.screen, Screen::Menu);
        assert_eq!(m.on_key(Key::F(4)), Outcome::Leave);
    }

    #[test]
    fn figure_is_fitted_and_cached() {
        let mut m = Model::new();
        (m.seed, m.screen) = (Seed::Decagon, Screen::Viewing);
        let (w, h) = (336, 440);
        let (n, spread) = {
            let fig = m.figure(w, h);
            let xs: Vec<i32> = fig.segments.iter().flat_map(|s| [s.0 .0, s.1 .0]).collect();
            let ys: Vec<i32> = fig.segments.iter().flat_map(|s| [s.0 .1, s.1 .1]).collect();
            assert!(*xs.iter().min().unwrap() >= 0 && *xs.iter().max().unwrap() < w);
            assert!(*ys.iter().min().unwrap() >= 0 && *ys.iter().max().unwrap() < h);
            (fig.triangles, xs.iter().max().unwrap() - xs.iter().min().unwrap())
        };
        assert_eq!(n, 340);
        assert!(spread > 300, "figure should fill the width, got {spread}");
        m.level = 5;
        assert_eq!(m.figure(w, h).triangles, 890);
    }
}
