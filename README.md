# Penrose Tiler

An aperiodic Penrose tiling generator for the [Precursor](https://precursor.dev) handheld, rendering P2 (kite and dart) tilings via Robinson triangle subdivision on the 336×536 monochrome 1-bit display.

## Features

- **Aperiodic tilings** — Penrose P2 patterns that never repeat
- **Two seed types** — Decagon and Star initial configurations
- **Adjustable detail** — Subdivision levels 1-7
- **Interactive zoom** — Change subdivision level while viewing
- **Golden ratio math** — Integer approximation (1618/1000) for subdivision

## Controls

| Key | Action |
|-----|--------|
| Up/Down | Navigate menu / change level while viewing |
| Left/Right | Toggle seed type / adjust level |
| Enter | Generate tiling / return to menu |
| Menu | Quit from main menu |

## Architecture

- `tiling.rs` — Robinson triangle subdivision, golden ratio interpolation, decagon/star seeds, edge extraction
- `app.rs` — 2-state machine (Menu → Viewing), interactive level adjustment
- `ui.rs` — Menu with info text, edge rendering with clipping
- `main.rs` — Standard Xous event loop

## How It Works

1. Start with a seed of 10 Robinson triangles (decagon or star)
2. Recursively subdivide each triangle using golden ratio splitting
3. Acute triangles split into 1 acute + 1 obtuse
4. Obtuse triangles split into 1 obtuse + 1 acute
5. After N levels, extract all triangle edges for rendering
6. Result: Penrose P2 aperiodic tiling with 5-fold symmetry

---

## Development

This app was developed using the methodology described in [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit) — an LLM-assisted approach to Precursor app development on macOS ARM64.

---

## Author

Made by Tyler Colby — [Colby's Data Movers, LLC](https://colbysdatamovers.com)

Contact: [tyler@colbysdatamovers.com](mailto:tyler@colbysdatamovers.com) | [GitHub Issues](https://github.com/tbcolby/precursor-penrose/issues)

---

## License

Licensed under the Apache License, Version 2.0.

See [LICENSE](LICENSE) for the full text.
