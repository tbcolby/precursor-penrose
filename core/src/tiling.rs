//! Penrose P3 (rhomb) tiling by Robinson-triangle deflation.
//!
//! A Robinson triangle is half of a rhomb, cut along the rhomb's diagonal:
//!
//! * acute (thin rhomb half): apex `a` of 36 degrees, legs `|ab| = |ac|`,
//!   base `|bc| = |ab| / phi`;
//! * obtuse (thick rhomb half): apex `a` of 108 degrees, legs `|ab| = |ac|`,
//!   base `|bc| = |ab| * phi`.
//!
//! Deflation (Robinson's rule, as in the standard golden-triangle subdivision):
//!
//! * acute `(a, b, c)`: `p = a + (b - a) / phi`, children acute `(c, p, b)`
//!   and obtuse `(p, c, a)`: two children;
//! * obtuse `(a, b, c)`: `q = b + (a - b) / phi`, `r = b + (c - b) / phi`,
//!   children obtuse `(r, c, a)`, obtuse `(q, r, b)` and acute `(r, q, a)`:
//!   three children.
//!
//! Counts therefore grow by phi squared per level. The previous version split
//! obtuse triangles in two, so its output was not a Penrose tiling. Edges drawn
//! are the rhomb sides; the diagonal shared by the two halves of a rhomb is
//! dropped.
//!
//! Coordinates are 16.16 pixels relative to the figure's centre.

use precursor_appkit_core::fixed::{cos, mul, sin, step_angle, TURN};

/// 16.16 point (pixels, relative to the figure centre).
pub type Pt = (i32, i32);
/// Integer pixel point.
pub type Px = (i32, i32);
/// A line segment in pixels.
pub type Seg = (Px, Px);

/// 1/phi in 16.16 (0.6180339887 * 65536 = 40503.5).
pub const INV_PHI: i64 = 40503;

/// The highest deflation level ever offered.
pub const MAX_LEVEL: u32 = 7;

/// Triangle budget: bounds the heap used by the triangle list and the edge
/// sort (about 28 bytes per triangle plus 60 bytes of edge entries).
pub const MAX_TRIANGLES: usize = 7000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    pub acute: bool,
    pub a: Pt,
    pub b: Pt,
    pub c: Pt,
}

/// `a + (b - a) / phi`, rounded to nearest.
fn toward(a: Pt, b: Pt) -> Pt {
    let f = |a: i32, b: i32| a + ((((b as i64 - a as i64) * INV_PHI) + 32768) >> 16) as i32;
    (f(a.0, b.0), f(a.1, b.1))
}

/// One deflation step.
pub fn subdivide(tris: &[Triangle]) -> Vec<Triangle> {
    // acute -> 2, obtuse -> 3
    let obtuse = tris.iter().filter(|t| !t.acute).count();
    let mut out = Vec::with_capacity(tris.len() * 2 + obtuse);
    for t in tris {
        if t.acute {
            let p = toward(t.a, t.b);
            out.push(Triangle { acute: true, a: t.c, b: p, c: t.b });
            out.push(Triangle { acute: false, a: p, b: t.c, c: t.a });
        } else {
            let q = toward(t.b, t.a);
            let r = toward(t.b, t.c);
            out.push(Triangle { acute: false, a: r, b: t.c, c: t.a });
            out.push(Triangle { acute: false, a: q, b: r, c: t.b });
            out.push(Triangle { acute: true, a: r, b: q, c: t.a });
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seed {
    /// The middle of a decagon larger than the screen, so tiles reach every edge.
    Full,
    /// Ten acute triangles around a point (a decagon: "sun" arrangement).
    Decagon,
    /// Five thick rhombs around a point (ten obtuse triangles): a five-pointed star.
    Star,
}

impl Seed {
    pub fn label(self) -> &'static str {
        match self {
            Seed::Full => "Full screen",
            Seed::Decagon => "Decagon",
            Seed::Star => "Star",
        }
    }

    /// The seed after this one (or before it, when `forward` is false).
    pub fn next(self, forward: bool) -> Seed {
        match (self, forward) {
            (Seed::Full, true) | (Seed::Star, false) => Seed::Decagon,
            (Seed::Decagon, true) | (Seed::Full, false) => Seed::Star,
            (Seed::Star, true) | (Seed::Decagon, false) => Seed::Full,
        }
    }

    /// Radius and centre that fit the seed in `w` x `h` pixels (or cover them,
    /// for [`Seed::Full`]).
    pub fn place(self, w: i32, h: i32) -> (i32, Px) {
        let (hw, hh) = ((w / 2 - 4).max(8), (h / 2 - 4).max(8));
        let mid = (w / 2, h / 2);
        match self {
            Seed::Decagon => (hw.min(hh), mid),
            // One point up: 0.951 r to each side, r above and 0.809 r below.
            Seed::Star => {
                let r = (hw * 1000 / 952).min(hh * 2000 / 1810);
                (r, (mid.0, mid.1 + r * 191 / 2000))
            }
            // The decagon's flat sides are 0.951 r from its centre.
            Seed::Full => (precursor_appkit_core::fixed::isqrt((w * w + h * h) as u64) as i32 * 1000 / 1900 + 2, mid),
        }
    }
}

fn polar_q16(r_q16: i32, angle: i32) -> Pt { (mul(r_q16, cos(angle)), mul(r_q16, sin(angle))) }

/// Starting triangles, `radius` pixels from the centre to the outermost vertex.
pub fn seed_triangles(seed: Seed, radius: i32) -> Vec<Triangle> {
    let r = radius << 16;
    match seed {
        Seed::Full | Seed::Decagon => (0..10)
            .map(|i| {
                let p = polar_q16(r, step_angle(i, 10));
                let q = polar_q16(r, step_angle(i + 1, 10));
                // alternate B/C so neighbours mirror and share the split leg
                let (b, c) = if i % 2 == 0 { (p, q) } else { (q, p) };
                Triangle { acute: true, a: (0, 0), b, c }
            })
            .collect(),
        Seed::Star => {
            // far vertex at `r`, apexes at r / phi, 36 degrees either side
            let s = ((r as i64 * INV_PHI + 32768) >> 16) as i32;
            // 18 degrees more than a multiple of 36, so that one point is straight up
            let angle = |k: i32| ((2 * k + 1) * TURN + 10) / 20;
            let mut v = Vec::with_capacity(10);
            for j in 0..5 {
                let far = polar_q16(r, angle(2 * j + 1));
                for k in [2 * j, 2 * j + 2] {
                    let apex = polar_q16(s, angle(k));
                    v.push(Triangle { acute: false, a: apex, b: (0, 0), c: far });
                }
            }
            v
        }
    }
}

/// Triangle count after `level` deflations: acute -> 1 acute + 1 obtuse,
/// obtuse -> 1 acute + 2 obtuse.
pub fn count_after(seed: Seed, level: u32) -> usize {
    let (mut a, mut o) = match seed {
        Seed::Full | Seed::Decagon => (10usize, 0usize),
        Seed::Star => (0, 10),
    };
    for _ in 0..level {
        (a, o) = (a + o, a + 2 * o);
    }
    a + o
}

/// Highest level whose triangle count stays within [`MAX_TRIANGLES`]
/// (7 for the decagon, 6 for the star).
pub fn max_level(seed: Seed) -> u32 {
    (0..=MAX_LEVEL).rev().find(|&l| count_after(seed, l) <= MAX_TRIANGLES).unwrap_or(0)
}

/// The triangles of `seed` after `level` deflations (capped at [`max_level`]).
pub fn generate(seed: Seed, radius: i32, level: u32) -> Vec<Triangle> {
    let mut tris = seed_triangles(seed, radius);
    for _ in 0..level.min(max_level(seed)) {
        tris = subdivide(&tris);
    }
    tris
}

/// Like [`generate`], keeping only triangles that reach into the box `half`
/// pixels either side of the centre. Children lie inside their parent, so what
/// is outside can be dropped at every step.
pub fn generate_within(seed: Seed, radius: i32, level: u32, half: Px) -> Vec<Triangle> {
    let (hx, hy) = (half.0 << 16, half.1 << 16);
    let mut tris = seed_triangles(seed, radius);
    for _ in 0..level.min(max_level(seed)) {
        tris = subdivide(&tris);
        tris.retain(|t| {
            let (x, y) = ([t.a.0, t.b.0, t.c.0], [t.a.1, t.b.1, t.c.1]);
            let hits = |v: [i32; 3], h: i32| v.iter().any(|&p| p >= -h) && v.iter().any(|&p| p <= h);
            hits(x, hx) && hits(y, hy)
        });
    }
    tris
}

/// Pixels between the shading lines on a thin rhomb.
pub const HATCH: i32 = 3;

/// Shading for the thin rhombs: lines across each acute triangle, parallel to
/// its base (the rhomb's short diagonal), so the two halves of a rhomb match.
pub fn hatching(tris: &[Triangle], origin: Px) -> Vec<Seg> {
    let mut out = Vec::new();
    for t in tris.iter().filter(|t| t.acute) {
        // height of the triangle in pixels, from the middle of the base to the apex
        let mid = ((t.b.0 / 2 + t.c.0 / 2) as i64, (t.b.1 / 2 + t.c.1 / 2) as i64);
        let (dx, dy) = (t.a.0 as i64 - mid.0, t.a.1 as i64 - mid.1);
        let height = (precursor_appkit_core::fixed::isqrt((dx * dx + dy * dy) as u64) >> 16) as i32;
        let n = (height / HATCH).max(1);
        let along = |p: Pt, k: i32| {
            let f = |a: i32, b: i32| a + ((b as i64 - a as i64) * k as i64 / n as i64) as i32;
            (f(t.a.0, p.0), f(t.a.1, p.1))
        };
        out.extend((1..n).map(|k| (px(along(t.b, k), origin), px(along(t.c, k), origin))));
    }
    out
}

fn px(p: Pt, origin: Px) -> Px { (origin.0 + ((p.0 + 32768) >> 16), origin.1 + ((p.1 + 32768) >> 16)) }

/// Rhomb edges as pixel segments, each drawn once. All three sides of every
/// triangle are collected; a base shared by two halves of a rhomb is dropped,
/// every other edge (including an unmatched base on the rim) is kept once.
pub fn edges(tris: &[Triangle], origin: Px) -> Vec<Seg> {
    let canon = |a: Px, b: Px| if a <= b { (a, b) } else { (b, a) };
    let mut all: Vec<(Seg, bool)> = Vec::with_capacity(tris.len() * 3);
    for t in tris {
        let (a, b, c) = (px(t.a, origin), px(t.b, origin), px(t.c, origin));
        all.push((canon(a, b), false));
        all.push((canon(a, c), false));
        all.push((canon(b, c), true));
    }
    all.sort_unstable();
    let mut out = Vec::new();
    let mut i = 0;
    while i < all.len() {
        let mut j = i;
        while j < all.len() && all[j].0 == all[i].0 {
            j += 1;
        }
        let glue = j - i >= 2 && all[i..j].iter().all(|e| e.1);
        let degenerate = all[i].0 .0 == all[i].0 .1;
        if !glue && !degenerate {
            out.push(all[i].0);
        }
        i = j;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHI: f64 = 1.618_033_988_749_895;

    fn f(p: Pt) -> (f64, f64) { (p.0 as f64 / 65536.0, p.1 as f64 / 65536.0) }

    fn dist(p: Pt, q: Pt) -> f64 {
        let (a, b) = (f(p), f(q));
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
    }

    fn area(t: &Triangle) -> f64 {
        let (a, b, c) = (f(t.a), f(t.b), f(t.c));
        ((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)).abs() / 2.0
    }

    fn inside(t: &Triangle, p: (f64, f64)) -> bool {
        let (a, b, c) = (f(t.a), f(t.b), f(t.c));
        let s = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| (p.0 - r.0) * (q.1 - r.1) - (q.0 - r.0) * (p.1 - r.1);
        let (d1, d2, d3) = (s(p, a, b), s(p, b, c), s(p, c, a));
        !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
    }

    #[test]
    fn inverse_phi_constant() {
        assert!((INV_PHI as f64 / 65536.0 - 1.0 / PHI).abs() < 1e-5);
    }

    /// Audit: the old seeds had a radius of 200 "pixels" fed to a /1000 scale, so
    /// every vertex collapsed to the centre (level 4: 480 edges, 1 distinct).
    #[test]
    fn decagon_seed_vertices_are_on_the_circle_at_36_degrees() {
        let tris = seed_triangles(Seed::Decagon, 200);
        assert_eq!(tris.len(), 10);
        let mut angles = Vec::new();
        for t in &tris {
            assert_eq!(t.a, (0, 0));
            for p in [t.b, t.c] {
                assert!((dist(p, (0, 0)) - 200.0).abs() < 0.01);
            }
            for p in [t.b, t.c] {
                let (x, y) = f(p);
                angles.push(y.atan2(x).to_degrees().rem_euclid(360.0));
            }
        }
        angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
        angles.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        assert_eq!(angles.len(), 10, "rim vertices must be distinct: {angles:?}");
        for (i, a) in angles.iter().enumerate() {
            assert!((a - 36.0 * i as f64).abs() < 0.2, "{angles:?}");
        }
    }

    #[test]
    fn star_seed_has_exact_side_ratios() {
        let tris = seed_triangles(Seed::Star, 200);
        assert_eq!(tris.len(), 10);
        for t in &tris {
            assert!(!t.acute);
            assert!((dist(t.b, t.c) - 200.0).abs() < 0.3, "base is the long diagonal");
            let leg = 200.0 / PHI;
            assert!((dist(t.a, t.b) - leg).abs() < 0.3);
            assert!((dist(t.a, t.c) - leg).abs() < 0.3);
        }
        // five thick rhombs of side 200/phi: area 5 s^2 sin 72 deg
        let s = 200.0 / PHI;
        let want = 5.0 * s * s * 72f64.to_radians().sin();
        let got: f64 = tris.iter().map(area).sum();
        assert!((got - want).abs() / want < 1e-3, "{got} vs {want}");
    }

    /// Audit: the obtuse rule split into two children with ratios (1, 2.62, 3.08).
    #[test]
    fn every_triangle_keeps_robinson_side_ratios() {
        for seed in [Seed::Decagon, Seed::Star] {
            for level in 0..=MAX_LEVEL {
                for t in generate(seed, 300, level) {
                    let (ab, ac, bc) = (dist(t.a, t.b), dist(t.a, t.c), dist(t.b, t.c));
                    assert!((ab - ac).abs() / ab < 0.005, "{seed:?} L{level}: legs {ab} {ac}");
                    let want = if t.acute { 1.0 / PHI } else { PHI };
                    assert!((bc / ab - want).abs() / want < 0.005, "{seed:?} L{level} acute={}: {}", t.acute, bc / ab);
                }
            }
        }
    }

    #[test]
    fn counts_follow_the_robinson_recurrence_and_grow_by_phi_squared() {
        // acute: a' = a + o, obtuse: o' = a + 2o
        let decagon = [10usize, 20, 50, 130, 340, 890, 2330, 6100];
        let star = [10usize, 30, 80, 210, 550, 1440, 3770];
        for (level, &n) in decagon.iter().enumerate() {
            assert_eq!(generate(Seed::Decagon, 200, level as u32).len(), n, "decagon level {level}");
        }
        for (level, &n) in star.iter().enumerate() {
            assert_eq!(generate(Seed::Star, 200, level as u32).len(), n, "star level {level}");
        }
        let g = |seed, l| generate(seed, 200, l).len() as f64;
        assert!((g(Seed::Decagon, 7) / g(Seed::Decagon, 6) - PHI * PHI).abs() < 0.05);
        assert!((g(Seed::Star, 6) / g(Seed::Star, 5) - PHI * PHI).abs() < 0.05);
    }

    #[test]
    fn total_area_is_conserved_by_deflation() {
        for seed in [Seed::Decagon, Seed::Star] {
            let a0: f64 = generate(seed, 300, 0).iter().map(area).sum();
            for level in 1..=MAX_LEVEL {
                let a: f64 = generate(seed, 300, level).iter().map(area).sum();
                assert!((a - a0).abs() / a0 < 2e-3, "{seed:?} L{level}: {a} vs {a0}");
            }
        }
    }

    /// Equal area is not enough (children could overlap and leave gaps), so
    /// check that no triangle's centroid lies inside another triangle.
    #[test]
    fn triangles_do_not_overlap() {
        for seed in [Seed::Decagon, Seed::Star] {
            let tris = generate(seed, 300, 3);
            for (i, t) in tris.iter().enumerate() {
                let g = ((f(t.a).0 + f(t.b).0 + f(t.c).0) / 3.0, (f(t.a).1 + f(t.b).1 + f(t.c).1) / 3.0);
                for (j, u) in tris.iter().enumerate() {
                    if i != j {
                        assert!(!inside(u, g), "{seed:?}: triangle {i} centroid inside {j}");
                    }
                }
            }
        }
    }

    #[test]
    fn memory_is_bounded_at_the_maximum_level() {
        assert!(std::mem::size_of::<Triangle>() <= 32);
        assert_eq!((max_level(Seed::Decagon), max_level(Seed::Star)), (7, 6));
        for seed in [Seed::Decagon, Seed::Star] {
            let n = generate(seed, 200, 99).len();
            assert!(n <= MAX_TRIANGLES, "{n}");
            assert_eq!(n, count_after(seed, max_level(seed)));
            for level in 0..=MAX_LEVEL {
                assert_eq!(generate(seed, 200, level).len(), count_after(seed, level.min(max_level(seed))));
            }
        }
    }

    /// The whole screen is tiled: every spot lies in some triangle.
    #[test]
    fn full_seed_covers_the_screen_and_drops_what_is_off_it() {
        for (w, h) in [(336, 456), (200, 300), (300, 200)] {
            let (r, _) = Seed::Full.place(w, h);
            for level in 1..=5 {
                let tris = generate_within(Seed::Full, r, level, (w / 2, h / 2));
                assert!(tris.len() < count_after(Seed::Full, level).max(21));
                for y in (-h / 2..=h / 2).step_by(23) {
                    for x in (-w / 2..=w / 2).step_by(23) {
                        assert!(tris.iter().any(|t| inside(t, (x as f64 + 0.3, y as f64 + 0.2))), "gap at {x},{y} L{level}");
                    }
                }
            }
        }
    }

    /// Playtest: the star's points were sideways.
    #[test]
    fn star_points_up_and_is_centred() {
        let (w, h) = (336, 456);
        let (r, origin) = Seed::Star.place(w, h);
        let e = edges(&generate(Seed::Star, r, 2), origin);
        let pts: Vec<Px> = e.iter().flat_map(|&(a, b)| [a, b]).collect();
        let top = pts.iter().map(|p| p.1).min().unwrap();
        assert!(pts.iter().filter(|p| p.1 == top).all(|p| (p.0 - w / 2).abs() <= 1), "one point, in the middle");
        let (x0, x1) = (pts.iter().map(|p| p.0).min().unwrap(), pts.iter().map(|p| p.0).max().unwrap());
        let bottom = pts.iter().map(|p| p.1).max().unwrap();
        assert!((x0 + x1 - w).abs() <= 2 && (top + bottom - h).abs() <= 4, "{x0}..{x1} {top}..{bottom}");
        assert!(x0 >= 0 && x1 < w && x1 - x0 > w - 14);
    }

    #[test]
    fn hatching_stays_inside_thin_rhombs() {
        let tris = generate(Seed::Decagon, 160, 4);
        let thin: Vec<&Triangle> = tris.iter().filter(|t| t.acute).collect();
        let lines = hatching(&tris, (0, 0));
        assert!(lines.len() > thin.len() * 3 && lines.len() < 3000);
        for (p, q) in lines.iter().step_by(17) {
            let m = ((p.0 + q.0) as f64 / 2.0, (p.1 + q.1) as f64 / 2.0);
            let near = |t: &&Triangle| [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|d| inside(t, (m.0 + d.0, m.1 + d.1)));
            assert!(thin.iter().any(near), "{p:?}-{q:?}");
        }
    }

    #[test]
    fn edges_are_real_geometry_not_one_point() {
        let tris = generate(Seed::Decagon, 200, 4);
        let e = edges(&tris, (168, 260));
        let mut pts: Vec<Px> = e.iter().flat_map(|&(a, b)| [a, b]).collect();
        pts.sort_unstable();
        pts.dedup();
        assert!(pts.len() > 100, "{} distinct vertices", pts.len());
        let (minx, maxx) = (pts.iter().map(|p| p.0).min().unwrap(), pts.iter().map(|p| p.0).max().unwrap());
        assert!(maxx - minx >= 380, "figure spans {} px", maxx - minx);
        assert!(e.iter().all(|&(a, b)| a != b));
    }

    #[test]
    fn shared_edges_are_drawn_once_and_rhomb_diagonals_are_dropped() {
        let tris = generate(Seed::Decagon, 300, 5);
        let e = edges(&tris, (0, 0));
        let mut sorted = e.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), e.len(), "duplicate edge");
        assert!(e.len() < tris.len() * 3 / 2, "{} edges for {} triangles", e.len(), tris.len());
    }
}
