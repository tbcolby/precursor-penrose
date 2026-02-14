//! UI rendering for Penrose Tiler.

extern crate alloc;
use alloc::format;
use alloc::string::String;

use gam::{Gam, Point, Line, TextView, TextBounds, GlyphStyle};

use crate::app::{PenroseApp, AppState, MenuField};

const SCREEN_W: i16 = 336;
const HEADER_H: i16 = 30;
const FOOTER_Y: i16 = 490;

fn draw_header(gam: &Gam, title: &str) {
    gam.draw_rectangle(Point::new(0, 0), Point::new(SCREEN_W, HEADER_H)).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, 2), Point::new(SCREEN_W - 8, HEADER_H)),
    );
    tv.style = GlyphStyle::Bold;
    tv.invert = true;
    tv.text = String::from(title);
    gam.post_textview(&mut tv).ok();
}

fn draw_footer(gam: &Gam, text: &str) {
    gam.draw_line(Line::new(Point::new(0, FOOTER_Y), Point::new(SCREEN_W, FOOTER_Y))).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, FOOTER_Y + 4), Point::new(SCREEN_W - 8, FOOTER_Y + 40)),
    );
    tv.style = GlyphStyle::Small;
    tv.text = String::from(text);
    gam.post_textview(&mut tv).ok();
}

pub fn draw(gam: &Gam, app: &PenroseApp) {
    gam.clear().ok();

    match app.state {
        AppState::Menu => draw_menu(gam, app),
        AppState::Viewing => draw_viewing(gam, app),
    }

    gam.redraw().ok();
}

fn draw_menu(gam: &Gam, app: &PenroseApp) {
    draw_header(gam, "Penrose Tiler");

    let fields: [(MenuField, String); 3] = [
        (MenuField::Seed, format!("Seed: < {} >", app.seed_type.label())),
        (MenuField::Level, format!("Level: < {} >", app.level)),
        (MenuField::Generate, String::from("[ Generate Tiling ]")),
    ];

    let start_y: i16 = 80;
    let line_h: i16 = 42;

    for (i, (field, label)) in fields.iter().enumerate() {
        let y = start_y + (i as i16) * line_h;
        let selected = app.menu_field == *field;

        if selected {
            gam.draw_rectangle(
                Point::new(4, y - 2),
                Point::new(SCREEN_W - 4, y + line_h - 8),
            ).ok();
        }

        let mut tv = TextView::new(
            TextBounds::BoundingBox(
                Point::new(12, y),
                Point::new(SCREEN_W - 12, y + line_h),
            ),
        );
        tv.style = GlyphStyle::Regular;
        if selected { tv.invert = true; }
        tv.text = label.clone();
        gam.post_textview(&mut tv).ok();
    }

    // Info
    let info_y = start_y + 3 * line_h + 20;
    let mut tv = TextView::new(
        TextBounds::BoundingBox(
            Point::new(12, info_y),
            Point::new(SCREEN_W - 12, info_y + 120),
        ),
    );
    tv.style = GlyphStyle::Small;
    tv.text = String::from(
        "Penrose tilings are aperiodic —\nthey never repeat!\n\n\
         Higher levels = more detail but\nslower to compute.\n\n\
         Arrows to adjust. Enter to generate."
    );
    gam.post_textview(&mut tv).ok();

    draw_footer(gam, "Menu: quit");
}

fn draw_viewing(gam: &Gam, app: &PenroseApp) {
    let title = format!("{} level={} ({} triangles)",
        app.seed_type.label(), app.level, app.triangle_count);
    draw_header(gam, &title);

    for &(x0, y0, x1, y1) in &app.edges {
        if y0 >= HEADER_H && y1 >= HEADER_H && y0 < FOOTER_Y && y1 < FOOTER_Y
           && x0 >= 0 && x1 >= 0 && x0 < SCREEN_W && x1 < SCREEN_W
        {
            gam.draw_line(Line::new(
                Point::new(x0, y0),
                Point::new(x1, y1),
            )).ok();
        }
    }

    draw_footer(gam, "Up/Down: level  Enter/Left: back");
}
