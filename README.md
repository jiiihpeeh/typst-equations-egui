# typst-equations-egui

Experimental **Typst equations → vector egui meshes** renderer.

Typst compiles and lays out one equation; this crate converts the resulting SVG
paths into egui triangle meshes. There is no browser, web view, KaTeX or
rasterized preview in the default path.

The scope is deliberately equation-only: callers pass Typst math source, the
crate wraps it in a math block, and it returns vector geometry plus a measured
baseline. It does not expose document, page, table or general Typst layout APIs.

Status: **0.1, experimental**. The API is intentionally small and will change
with Typst releases. Native targets only for now; wasm is a later experiment.

## Quick start

```rust
use typst_equations_egui::{RenderOptions, TypstRenderer};
use typst_equations_egui::egui;

let mut renderer = TypstRenderer::with_stix()?;
let options = RenderOptions {
    size_pt: 28.0,
    display: true,
    color: None,      // use the UI text color in `paint`
    max_width: None,  // fit to the available width in `paint`
};

// Convenience: measure, allocate space and paint centered display math.
renderer.paint(ui, "rho = m_i / V_gamma", &options)?;

// Core: get geometry plus measurements for a custom layout.
let rendered = renderer.render("rho = m_i / V_gamma", &options)?;
let top_left = egui::pos2(x, y);
for mut shape in rendered.shapes {
    shape.translate(top_left.to_vec2());
    ui.painter().add(shape);
}
let size = rendered.size;         // egui points
let baseline = rendered.baseline; // points from the top of `size`
```

The crate re-exports the `egui` version it was built against:

```rust
use typst_equations_egui::egui;
```

## Examples

```sh
cargo run --example basic    # live editor, display/inline toggle, size slider
cargo run --example inline   # inline math with a visible baseline marker
cargo run --example svg -- "a^2 + b^2 = c^2"  # print the intermediate SVG
```

## API

- `TypstRenderer::new(fonts)` — raw OpenType/TrueType bytes. The first font is
  the base math font; further fonts are registered as fallbacks.
- `TypstRenderer::with_stix()` — convenience constructor with the bundled STIX
  Two Math face (feature `stix`, enabled by default).
- `render(math, options)` — returns `RenderedMath { shapes, size, baseline }`.
- `paint(ui, math, options)` — measures, allocates and paints into a `Ui`.
- `render_svg(math, options)` — escape hatch for the intermediate SVG.
- `clear_cache()`, `cache_len()` — cache control and diagnostics.
- `font_family()`, `font_families()` — inspect the registered fonts.

`RenderOptions`:

| field | meaning |
| --- | --- |
| `size_pt` | em size in egui points |
| `display` | block/display math vs inline math (affects Typst style and baseline) |
| `color` | text color; `None` is black in `render` and the UI text color in `paint` |
| `max_width` | scale the resulting geometry down if it is wider than this |

Color and `max_width` are **not** part of the compile cache. Changing a theme
recolors vertices, and changing the width scales existing geometry; neither
recompiles Typst.

## Pipeline

```text
math string
  → wrap in a detached Typst source with an auto-sized page
  → typst::compile::<PagedDocument>
  → typst_svg::svg(page)
  → usvg parses paths, groups and transforms
  → lyon fills/strokes tessellation
  → one egui::Mesh
  → crop, add padding, translate to (0, 0)
```

Typst emits glyphs as SVG paths, so there is no font rasterization after
compilation. SVG coordinates are scaled by `0.75` because usvg works in 96-DPI
pixels while Typst sizes are in points.

## What is supported

- Typst equation/math syntax: fractions, roots, scripts, Greek, operators,
  large operators, accents, `text(...)`, alignment, `cases` and multi-line
  equations.
- Display and inline math.
- Fills, strokes, group opacity and transforms.
- Recoloring without recompiling.
- Fit-to-width scaling of the resulting vector geometry.

## Current limitations

- Math-only convenience wrapper; no general Typst documents or page API yet.
- Clip paths, masks, filters, gradients and patterns are **rejected** with
  `Error::Unsupported` rather than rendered incorrectly.
- Stroke dash patterns are drawn solid, and explicit SVG paint order is
  approximated as fill-then-stroke. Typst equations do not normally use either.
- Text and image SVG nodes are rejected. Typst currently outlines text, so this
  does not affect normal equations.
- Output is a single-color mesh: per-element Typst fill colors are replaced by
  `RenderOptions::color` so themes can be switched without recompiling.
- No async or worker compilation; `render` is synchronous and cached.
- Native only for now; wasm has not been measured.
- `max_width` scales the SVG geometry; it does not re-wrap a formula.

## Safety and robustness

- The Typst world exposes only one detached source. There is no filesystem,
  network, package or system-font access.
- Equation source is limited to 16 KiB and 64 levels of bracket nesting.
- Tessellation is limited to 1,000,000 vertices per formula.
- The compiled-scene cache is bounded to 64 scenes and approximately 64 MiB.
- Compilation and SVG conversion are wrapped in `catch_unwind` at the API
  boundary, so a Typst panic becomes `Error::Panic` instead of unwinding into
  the caller's UI.

## Performance and size

Measured on an AMD Ryzen 5 4600H (x86_64), Rust 1.100.1, optimized release
build. The performance sample uses ten representative formulas; Typst's
process-wide `comemo` cache is cleared before each compile sample.

| operation | p50 | p95 |
| --- | --- | --- |
| compile + tessellate (cache miss) | ~1.1 ms | ~1.5 ms |
| cache hit (recolor + shape clone) | ~0.001 ms | ~0.002 ms |

Example binary sizes with `strip`, fat LTO and `codegen-units = 1`:

| binary | includes | size |
| --- | --- | --- |
| `basic` / `inline` | renderer + eframe/glow/winit | ~39 MiB |
| `svg` | renderer only (CLI) | ~31 MiB |

The Typst compiler dominates the binary. Without fat LTO the same examples are
~45 MiB and ~36 MiB. A wasm build has not been measured; expect a substantial
module because the compiler is included.

These numbers are a snapshot, not a guarantee. Run
`cargo test --release -- --ignored --nocapture` and build the examples locally
to measure your own target.

## Fonts

The optional `stix` feature bundles STIX Two Math under the SIL Open Font
License. See `assets/STIXTwoMath-OFL.txt`. Callers can supply another MATH font
with `TypstRenderer::new`.

With `--no-default-features`, any OpenType/TrueType MATH font can be passed to
`TypstRenderer::new`. The bundled examples use `with_stix`, so they require the
default `stix` feature.

## License

MIT OR Apache-2.0. STIX Two Math is distributed under the SIL Open Font
License, included alongside the font.
