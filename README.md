# typst-egui

Experimental **Typst math → vector egui meshes** renderer.

Typst compiles the formula and lays it out; this crate converts the resulting
SVG paths into egui triangle meshes. There is no browser, web view, KaTeX or
rasterized preview in the default path.

Status: **0.1, experimental**. The API is intentionally small and will change
with Typst releases.

## Example

```rust
use typst_egui::{RenderOptions, TypstRenderer};

let mut renderer = TypstRenderer::with_stix()?;
let options = RenderOptions {
    size_pt: 28.0,
    display: true,
    color: None,       // use the UI text color in `paint`
    max_width: None,   // fit to the available width
};
renderer.paint(ui, "rho = m_i / V_gamma", &options)?;
```

Run the demo:

```sh
cargo run --example basic
```

## API

- `TypstRenderer::new(fonts)` — supply raw OpenType font bytes; the first font
  is used as the base math font.
- `TypstRenderer::with_stix()` — bundled STIX Two Math convenience feature.
- `render(math, options)` — returns `RenderedMath { shapes, size }`.
- `paint(ui, math, options)` — renders and paints into an egui `Ui`.
- `render_svg(...)` — escape hatch for the intermediate SVG.
- `clear_cache()` — clear compiled scenes.

## What is supported

- Typst math syntax (fractions, roots, scripts, Greek, operators, alignment)
- Fills, strokes, groups and transforms
- Recoloring without recompiling
- Display and inline math
- Fit-to-width scaling of the resulting vector geometry

## Current limitations

- Math-only convenience wrapper; no general Typst documents/pages yet.
- Clip paths, masks, filters, gradients and patterns are not implemented.
- Text and image SVG nodes are skipped.
- Native only for now; wasm is a later experiment.
- No async/worker compilation; `render` is synchronous and cached.

The full Typst compiler is large. Expect a substantial native binary and a
multi-megabyte wasm module if this is used on the web.

## Fonts

The optional `stix` feature bundles STIX Two Math under the SIL Open Font
License. See `assets/STIXTwoMath-OFL.txt`. Callers can supply another MATH font
with `TypstRenderer::new`.

## License

MIT OR Apache-2.0. STIX Two Math is distributed under the SIL Open Font
License, included alongside the font.
