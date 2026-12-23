use precursor_appkit_core::keys::Key;

use crate::model::*;
use crate::plane::*;
use crate::raster::*;

const W: usize = 336;
const H: usize = 443;

fn window(at: (i64, i64), side: i32) -> Window { Window { at, side: side * SUB, size: (W as i32, H as i32) } }

fn dark(r: &Raster) -> usize { (0..r.height()).map(|y| r.runs(y).map(|(_, n)| n).sum::<usize>()).sum() }

/// The point of the whole thing: no gaps, no overlaps, at home, at the edge of
/// the world, and while the tiles turn.
#[test]
fn tiles_cover_every_dot_exactly_once() {
    let mut plane = Plane::new();
    let far = FAR * UNIT;
    for (i, at) in [(0, 0), (far, -far), (-123_456 * UNIT, 777 * UNIT), (UNIT / 3, 5 * UNIT)].into_iter().enumerate() {
        plane.shift((UNIT / 11 * i as i64, UNIT / 17 * i as i64));
        for side in [SIDES[0], 30, SIDES[SIDES.len() - 1]] {
            let tiles = plane.seen(&window(at, side));
            let mut area = 0i64;
            let mut cover = Raster::new(W, H);
            for t in &tiles {
                cover.shape(&t.at);
                let mut one = Raster::new(W, H);
                one.shape(&t.at);
                one.fill();
                area += dark(&one) as i64;
            }
            cover.fill();
            // All dark: covered an odd number of times. And the areas add up to one layer.
            assert_eq!(dark(&cover), W * H, "gaps at {at:?}, side {side}");
            assert_eq!(area, (W * H) as i64, "overlaps at {at:?}, side {side}");
        }
    }
}

#[test]
fn there_are_1_618_thick_tiles_to_a_thin_one() {
    let tiles = Plane::new().seen(&Window { at: (4000 * UNIT, 0), side: 6 * SUB, size: (800, 800) });
    let thin = tiles.iter().filter(|t| t.thin()).count();
    let ratio = (tiles.len() - thin) as f64 / thin as f64;
    assert!((1.60..1.64).contains(&ratio), "{ratio}");
}

/// The matching rules allow only these heights; with a wrong sum of the moves
/// a sixth one turns up, and it is some other tiling.
#[test]
fn corners_have_four_heights() {
    let mut plane = Plane::new();
    for shift in [(0, 0), (UNIT / 5, UNIT / 9)] {
        plane.shift(shift);
        let tiles = plane.seen(&window((99 * UNIT, 12 * UNIT), 12));
        let mut seen: Vec<i32> = tiles.iter().flat_map(|t| [t.height(), t.height() + 1, t.height() + 2]).collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 4, "{seen:?}");
    }
}

#[test]
fn home_looks_the_same_from_five_sides() {
    // The middle of the picture is a corner where five equal tiles meet.
    let tiles = Plane::new().seen(&window((0, 0), 30));
    let mid = (W as i32 * SUB / 2, H as i32 * SUB / 2);
    let around: Vec<&Tile> = tiles.iter().filter(|t| t.at.iter().any(|p| (p.0 - mid.0).abs() < 4 && (p.1 - mid.1).abs() < 4)).collect();
    assert_eq!(around.len(), 5);
    assert!(around.iter().all(|t| !t.thin()));
    assert!(tiles[..5].iter().all(|t| around.contains(&t)), "laid first");
}

#[test]
fn a_small_shift_turns_some_tiles_and_leaves_the_rest() {
    let mut plane = Plane::new();
    plane.shift((UNIT / 7, UNIT / 13));
    let a = plane.seen(&window((0, 0), 30));
    plane.shift((UNIT / 7 + UNIT / 20, UNIT / 13));
    let b = plane.seen(&window((0, 0), 30));
    let same = a.iter().filter(|t| b.iter().any(|u| u.at == t.at)).count();
    assert!(same * 10 > a.len() * 6 && same < a.len(), "{same} of {}", a.len());
}

#[test]
fn every_look_has_something_to_see() {
    let tiles = Plane::new().seen(&window((40 * UNIT, 0), 30));
    let (mut out, mut grey) = (Raster::new(W, H), Raster::new(W, H));
    let mut shares = Vec::new();
    for look in LOOKS {
        paint(&tiles, look, &mut out, &mut grey);
        shares.push(dark(&out) * 100 / (W * H));
    }
    assert!(shares.iter().all(|s| (3..70).contains(s)), "{shares:?}");
}

#[test]
fn opening_lays_the_tiles_from_the_middle() {
    let mut m = Model::new();
    let mut r = Raster::new(W, H);
    m.render(&mut r);
    assert_eq!(dark(&r), 0);
    assert!(m.animating() && m.laying());
    let mut last = 0;
    let mut steps = 0;
    while m.laying() {
        m.tick();
        m.render(&mut r);
        steps += 1;
        assert!(dark(&r) > last || !m.laying());
        last = dark(&r);
    }
    assert!((12..30).contains(&steps), "{steps}");
    // then they turn, and at the end of the lap home is whole again
    let first = r.clone();
    let mut changed = 0;
    for _ in 0..512 {
        m.tick();
        let before = r.clone();
        m.render(&mut r);
        changed += (r != before) as usize;
        assert!(!m.laying(), "nothing is laid again");
    }
    assert!(changed > 100, "{changed}");
    assert!(r == first);
}

#[test]
fn keys_walk_and_change_the_size() {
    let mut m = Model::new();
    assert_eq!(m.place(), "At home");
    (0..40).for_each(|_| assert_eq!(m.on_key(Key::Up), Outcome::Stay));
    assert_eq!(m.place(), "47 tiles north of home");
    (0..40).for_each(|_| assert_eq!(m.on_key(Key::Left), Outcome::Stay));
    assert_eq!(m.place(), "66 tiles north west of home");
    m.on_key(Key::Char('n'));
    assert!(m.place().contains(','), "{}", m.place());
    assert!(m.laying());
    m.on_key(Key::Char('h'));
    assert_eq!(m.place(), "At home");
    (0..20).for_each(|_| assert_eq!(m.on_key(Key::Char(',')), Outcome::Stay));
    assert_eq!(m.side, 0);
    m.on_key(Key::Char('.'));
    assert_eq!(m.side, 1);
    assert_eq!(m.look(), Look::Two);
    m.on_key(Key::Char(' '));
    assert_eq!(m.look(), Look::Stars);
    assert_eq!(m.on_key(Key::Backspace), Outcome::Leave);
}

#[test]
fn nobody_walks_off_the_world() {
    let mut m = Model::new();
    let mut r = Raster::new(60, 60);
    m.side = 0;
    for _ in 0..60 {
        m.at = (FAR * UNIT, -FAR * UNIT);
        m.on_key(Key::Right);
        m.on_key(Key::Up);
    }
    m.render(&mut r);
    assert_eq!(m.at, (FAR * UNIT, -FAR * UNIT));
}

#[test]
fn left_alone_the_words_go_and_later_it_rests() {
    let mut m = Model::new();
    let mut r = Raster::new(W, H);
    for _ in 0..60 {
        m.tick();
        m.render(&mut r);
    }
    assert!(!m.words() && m.animating());
    (0..9000).for_each(|_| m.tick());
    assert!(!m.animating());
    m.on_key(Key::Enter);
    assert!(m.animating() && !m.held, "a key wakes it");
    m.on_key(Key::Enter);
    assert!(m.held && !m.animating() && m.words());
}
