# Penrose Tiler — Build Notes

## What This Is
Aperiodic Penrose P2 (kite/dart) tiling generator for Precursor via Robinson triangle subdivision.

## Key Decisions
- **Robinson triangles**: Half-kite (acute) and half-dart (obtuse) triangles that subdivide recursively
- **Golden ratio as 1618/1000**: Integer approximation of φ, good enough for visual tiling
- **Level cap at 7**: At level 7, ~10×2^7 ≈ 1280 triangles, ~3840 edges — manageable on Precursor
- **Interactive level change**: Up/Down in viewing mode recomputes tiling at new level — quick feedback loop
- **Two seed types**: Decagon (10 acute triangles) and Star (10 obtuse triangles) give different visual character

## Architecture
- 2 states: Menu, Viewing
- tiling.rs is self-contained, no Xous deps
- Subdivision is a simple list-to-list transform, easy to iterate
