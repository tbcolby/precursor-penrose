# Penrose Tiler

Penrose's two rhombs for the [Precursor](https://precursor.dev) handheld: an endless floor that never repeats. The tiles are laid from the middle outwards when it opens. Then walk: the floor goes on for a million tiles in every direction, and no place is quite like another. Stand still and the tiles start to turn, three at a time, into another floor that is just as perfect.

Not tested on a real device. Checked with the Xous image in an emulator, clippy, lint and host tests; `capture.py` has not been run.

## How it works

- **De Bruijn's pentagrid.** Five sets of parallel lines, turned 72 degrees from one another. Every crossing of two lines is a tile, and its place follows from the strips of the other three sets it falls in. Any part of the plane costs the same, and nothing is remembered of the way there.
- **Turning tiles.** Moving the five sets a little, without changing the sum of the moves, gives another Penrose tiling. On the way hexagons of three tiles flip round. The moves go round a circle through nothing, so home comes back whole.
- Lengths are 28.36 fixed point, products are 128 bits wide, so tiles meet to the dot even a million tiles from home. A test counts every dot at home, at the edge and in between: covered once, never twice.
- Other tests check the golden ratio of thick to thin tiles, the four corner heights that the matching rules allow, and that home looks the same from five sides.
- Four ways to colour the tiles, and one with lines only: the thin ones black, stars and suns, boxes lit from one side, and rivers, which follow one set of lines and never meet.
- Shapes are filled by parity: each edge flips one bit in every row it crosses, one sweep fills them all. Only dots that changed are painted.
- The words go after 40 steps without a key, and after 4,000 everything rests to save the battery; any key wakes it. The pump runs only while the app is in front and tiles move.

## Keys

| Keys | |
|---|---|
| Arrows | walk |
| Space | colours |
| `,` `.` (or `-` `+`) | smaller or bigger tiles |
| N | somewhere far away |
| H | home |
| R or F1 | lay the tiles again |
| Enter | hold still, or let go |
| Backspace or F4 | leave |

The `∴` menu key belongs to the OS.

## Storage

Nothing is saved. It always opens at home.

## Layout

```
core/src/plane.rs   the endless plane, and how to colour it
core/src/raster.rs  one-bit picture filled by parity
core/src/model.rs   where one stands, keys, laying, turning, when to rest
core/src/tests.rs   no gaps or overlaps, golden ratio, corner heights, keys
src/main.rs         registration, message routing, pump control
src/app.rs          keys -> core, drawing
```

Building: `bin/integrate --xous-root <xous-core> --grade <this repo>` from [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit). Host tests: `cd core && cargo test`. Manifest: `manifest-fragment.json`, key `penrose` (GAM app name `gam::APP_NAME_PENROSE`).

## Limitations

- The world ends 1,048,576 tiles from home, where the arrows stop.
- The boxes have three tones on ten kinds of tile, so not every heap makes sense.

## Author

Made by Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Apache-2.0, see [LICENSE](LICENSE).
