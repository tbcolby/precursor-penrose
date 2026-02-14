//! State machine for Penrose Tiler.
//!
//! States:
//!   Menu      — choose seed type and subdivision level
//!   Viewing   — display the tiling

extern crate alloc;
use alloc::vec::Vec;
use alloc::format;

use crate::tiling;

const KEY_UP: char = '\u{F700}';
const KEY_DOWN: char = '\u{F701}';
const KEY_LEFT: char = '\u{F702}';
const KEY_RIGHT: char = '\u{F703}';
const KEY_ENTER: char = '\u{000D}';
const KEY_MENU: char = '\u{2234}';

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Menu,
    Viewing,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SeedType {
    Decagon,
    Star,
}

impl SeedType {
    pub fn label(&self) -> &'static str {
        match self {
            SeedType::Decagon => "Decagon",
            SeedType::Star => "Star",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuField {
    Seed,
    Level,
    Generate,
}

pub struct PenroseApp {
    pub state: AppState,
    pub needs_redraw: bool,

    pub menu_field: MenuField,
    pub seed_type: SeedType,
    pub level: i32,

    // Rendered edges
    pub edges: Vec<(i16, i16, i16, i16)>,
    pub triangle_count: usize,
}

impl PenroseApp {
    pub fn new() -> Self {
        Self {
            state: AppState::Menu,
            needs_redraw: true,
            menu_field: MenuField::Seed,
            seed_type: SeedType::Decagon,
            level: 4,
            edges: Vec::new(),
            triangle_count: 0,
        }
    }

    fn compute_tiling(&mut self) {
        let cx = 0i32;
        let cy = 0i32;
        let radius = 200i32;

        let mut triangles = match self.seed_type {
            SeedType::Decagon => tiling::initial_decagon(cx, cy, radius),
            SeedType::Star => tiling::initial_star(cx, cy, radius),
        };

        for _ in 0..self.level {
            triangles = tiling::subdivide(&triangles);
        }

        self.triangle_count = triangles.len();

        // Convert to screen edges
        let screen_cx: i16 = 168;
        let screen_cy: i16 = 260;
        let scale = 1; // already sized via radius
        self.edges = tiling::edges_to_screen(&triangles, scale, screen_cx, screen_cy);
    }

    pub fn handle_key(&mut self, key: char) -> bool {
        self.needs_redraw = true;
        match self.state {
            AppState::Menu => self.handle_menu(key),
            AppState::Viewing => self.handle_viewing(key),
        }
    }

    fn handle_menu(&mut self, key: char) -> bool {
        match key {
            KEY_MENU => return false,
            KEY_UP => {
                self.menu_field = match self.menu_field {
                    MenuField::Seed => MenuField::Generate,
                    MenuField::Level => MenuField::Seed,
                    MenuField::Generate => MenuField::Level,
                };
            }
            KEY_DOWN => {
                self.menu_field = match self.menu_field {
                    MenuField::Seed => MenuField::Level,
                    MenuField::Level => MenuField::Generate,
                    MenuField::Generate => MenuField::Seed,
                };
            }
            KEY_LEFT | KEY_RIGHT => {
                match self.menu_field {
                    MenuField::Seed => {
                        self.seed_type = match self.seed_type {
                            SeedType::Decagon => SeedType::Star,
                            SeedType::Star => SeedType::Decagon,
                        };
                    }
                    MenuField::Level => {
                        let delta = if key == KEY_RIGHT { 1 } else { -1 };
                        self.level = (self.level + delta).max(1).min(7);
                    }
                    _ => {}
                }
            }
            KEY_ENTER => {
                if self.menu_field == MenuField::Generate {
                    self.compute_tiling();
                    self.state = AppState::Viewing;
                } else if self.menu_field == MenuField::Seed {
                    self.seed_type = match self.seed_type {
                        SeedType::Decagon => SeedType::Star,
                        SeedType::Star => SeedType::Decagon,
                    };
                }
            }
            _ => {}
        }
        true
    }

    fn handle_viewing(&mut self, key: char) -> bool {
        match key {
            KEY_MENU | KEY_LEFT | KEY_ENTER => {
                self.state = AppState::Menu;
            }
            KEY_UP => {
                // Increase level and recompute
                if self.level < 7 {
                    self.level += 1;
                    self.compute_tiling();
                }
            }
            KEY_DOWN => {
                if self.level > 1 {
                    self.level -= 1;
                    self.compute_tiling();
                }
            }
            _ => {}
        }
        true
    }
}
