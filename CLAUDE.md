# Penrose Tiler: agent notes

- Package `penrose`; GAM app name `gam::APP_NAME_PENROSE` (manifest key `penrose`, context name "Penrose Tiler"); xous-names server `_Penrose Tiler_`.
- `core/` (`penrose-core`) holds the pentagrid `Plane` (any window of the endless tiling), the parity `Raster` and the `Model`, with no Xous dependencies. Run `cd core && cargo test`.
- Lengths are Q36 `i64`, the five directions are constants in `plane.rs`; the sums of the moves must stay a whole number or it is no Penrose tiling.
- `src/` is the shell: `UxType::Framebuffer`, raw keys, a pump while tiles move, the raster's runs drawn with `Screen::fill_rects`.
- Gate: `xous-dev-toolkit/bin/integrate --xous-root <tree> --grade <repo>`.
