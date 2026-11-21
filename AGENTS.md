# Penrose Tiler: agent notes

- Package `penrose`; GAM app name `gam::APP_NAME_PENROSE` (manifest key `penrose`, context name "Penrose Tiler"); xous-names server `_Penrose Tiler_`.
- `core/` (`penrose-core`) holds the P3 Robinson deflation (acute -> 2, obtuse -> 3), the decagon and star seeds, edge extraction and the menu `Model`, with no Xous dependencies. Run `cd core && cargo test`.
- Geometry is 16.16 pixels; trig is `precursor_appkit_core::fixed`. Never add a local sine table.
- `src/` is the shell: `UxType::Framebuffer`, raw keys, no pump, tiling drawn with `Screen::lines`.
- Gate: `xous-dev-toolkit/bin/integrate --xous-root <tree> --grade <repo>`.
