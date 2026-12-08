# typst-equations-egui 0.3.0

Typst equations can now be exported as standalone **SVG** and **PNG** files in
every build, including the minimal equation-only default.

## Highlights

- **SVG export everywhere:** `TypstRenderer::render_svg` no longer requires the
  `svg-backend` feature. It serializes the same vector paths the egui renderer
  uses, so curves stay as curves, and it honors `RenderOptions::color`.
- **New PNG export:** `TypstRenderer::render_png` returns a `PngImage` with
  encoded PNG bytes and pixel dimensions. PNGs are rasterized from the vector
  scene with 4×4 supersampling and encoded with `fdeflate`.
- **`PngOptions`:** control the pixel scale (for HiDPI exports) and an optional
  background color. The default background is transparent.
- **New `export` example:** writes an equation to both `.svg` and `.png`.
- The minimal `release-size` renderer remains **9.8 MiB** (10,254,904 bytes)
  when PNG export is not linked in.

## Usage

```rust
use typst_equations_egui::{PngOptions, RenderOptions, TypstRenderer};

let renderer = TypstRenderer::with_stix()?;
let options = RenderOptions::default();

let svg = renderer.render_svg("E = m c^2", &options)?;
std::fs::write("equation.svg", svg)?;

let png = renderer.render_png(
    "E = m c^2",
    &options,
    &PngOptions {
        scale: 2.0,       // 2 pixels per egui point
        background: None, // transparent
    },
)?;
std::fs::write("equation.png", png.data)?;
```

Large PNG outputs are bounded to 16,384 px per side and 16,777,216 pixels total.
Exports ignore `RenderOptions::max_width` and keep the equation's natural size.

## Install from Git

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.3.0" }
```

For the full/SVG mesh backend:

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.3.0", features = ["full"] }
```

## Notes

- The default build is still equation-only and does not require the SVG backend
  for exports.
- crates.io publishing remains intentionally disabled; releases are distributed
  from this Git repository.
- The public API is experimental and may change with Typst releases.
