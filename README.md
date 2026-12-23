# Penrose Tiler

Penrose P3 (thick and thin rhomb) tilings for the [Precursor](https://precursor.dev) handheld, built by Robinson triangle deflation and drawn on the 1-bit display.

Version 0.2. Not yet run on Renode or hardware: `capture.py` is written but unrun.

## Features

- Correct P3 deflation. A Robinson triangle is half a rhomb. An acute triangle (36 degree apex) splits into 2 children, an obtuse one (108 degree apex) into 3, so triangle counts grow by phi squared (about 2.6x) per level. Tests check the side ratios of every triangle at every level, that total area is conserved, that no triangles overlap, and the exact counts (decagon 10, 20, 50, 130, 340, 890, 2,330, 6,100).
- Three shapes: Full screen (tiles reach every edge), Decagon (ten acute triangles around a point) and Star (five thick rhombs, ten obtuse triangles, one point up).
- Levels 1 to 7 (the star stops at 6; see below). Up/Down in the viewer changes the level in place, Left/Right the shape.
- The thin rhombs are shaded with fine lines, which makes the pattern stand out. Space turns the shading off and on.
- The menu shows the tiling, small, as you change it.
- Rhomb edges only: the diagonal shared by the two halves of a rhomb is not drawn and shared edges are drawn once. The outer rim keeps its unmatched edges.
- Fitted to the canvas and centred, drawn as batched line segments clipped to the content area.
- Integer maths only: 16.16 coordinates, 1/phi = 40503/65536, shared fixed-point trig from `precursor-appkit-core`.

## Keys

Every screen leaves with Backspace or F4 (the `∴` menu key belongs to the OS).

| Screen | Keys |
|--------|------|
| Menu | Up/Down choose a field, Left/Right change shape or level, Enter on the level or Draw it opens the tiling (Enter on Shape changes it), Backspace/F4 leave the app |
| Tiling | Up/Down level, Left/Right shape, Space shading, Enter/Backspace/F4 back to the menu |

## Storage

Nothing is saved.

## Layout

```
core/          penrose-core: Robinson deflation, seeds, edge extraction, menu state (16 tests)
src/main.rs    registration and message routing (no pump: nothing animates)
src/app.rs     keys -> core, drawing
```

Building: `bin/integrate --xous-root <xous-core> --grade <this repo>` from [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit). Host tests: `cd core && cargo test`. Manifest: `manifest-fragment.json`, key `penrose` (GAM app name `gam::APP_NAME_PENROSE`).

## Fixed in the December 2026 playtest

- The star lay on its side; it now stands on two points and is centred by its real outline.
- The note in the menu was pushed to the foot of the screen and cut off.
- Left in the viewer went back to the menu while Right did nothing; both now change the shape.

## Fixed from the 0.1 audit

- Seed radius 200 "pixels" was fed to a `/1000` scale, so every vertex became the centre and the screen showed one dot. Coordinates are now 16.16 pixels; a test checks the seed vertices lie on the circle at 36 degree steps and that a level-4 figure has over 100 distinct vertices spanning the circle.
- The shared sine returned 0 at 90 degrees; replaced by `fixed::sin/cos` (tested against f64).
- Obtuse triangles split into 2 children: not a Penrose tiling. Now 3 children, checked as above.
- The "star" seed emitted overlapping double triangles that were not Robinson triangles. It is replaced by a real star: five thick rhombs around a point, with exact side ratios and area tested.
- Docs said P2 (kite and dart) while the code was P3 (rhombs): the docs say P3.
- Every triangle edge was drawn, including rhomb diagonals, and interior edges twice: only rhomb sides are drawn, once.
- Segments with one end off screen were dropped: they are clipped.
- phi as 1618/1000 with truncating lerp: 16.16 with rounding.
- Unbounded growth: a triangle budget of 7,000 (about 200 KB of triangles at the top level) limits the level.

## Limitations

- The star seed tops out at level 6 (3,770 triangles) because level 7 would exceed the 7,000-triangle budget; the decagon reaches level 7 (6,100).
- Level 7 is computed in one go when you press the key (about 6,000 triangles plus an edge sort). It is not sliced.
- The figure is clipped to the canvas, not zoomable or pannable.
- Full screen is the middle of a larger decagon, with tiles that miss the screen dropped at each level; its centre is always the same five-fold point.

## Author

Made by Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Apache-2.0, see [LICENSE](LICENSE).
