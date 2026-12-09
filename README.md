# typst-equations-egui

Experimental **Typst equations → vector egui meshes** renderer.

Typst compiles and lays out one equation; this crate turns the compiled layout
into vector egui triangle meshes. The minimal build walks Typst frames directly;
the full build uses Typst's SVG output. The same vector paths can be exported as
SVG or rasterized to PNG. There is no browser, web view, KaTeX or bitmap preview
in the UI path.

Status: **0.4, experimental**. The API is intentionally small and will change
with Typst releases. Native is the supported target; a wasm build has been
measured experimentally (see [`docs/wasm-experiment.md`](docs/wasm-experiment.md)).
See [`docs/continuation-plan.md`](docs/continuation-plan.md) for the next
milestones and distribution decisions.

## Scope

The crate renders **one equation at a time**. It is not a Typst document
renderer.

In scope:

- Display and inline math with a measured size and baseline.
- Glyph outlines, fills, strokes, groups, transforms and group opacity.
- Math matrices, `cases`, aligned and multi-line equations.
- Caller-supplied math fonts plus the optional bundled STIX face.
- Theme recoloring and fit-to-width geometry scaling.
- SVG and PNG export of a single equation.

Out of scope by design:

- Full documents, pages, headers/footers, page breaks, headings, lists, figures
  and document tables.
- Images inside equations, citations/bibliographies, HTML/PDF export and Typst
  packages.
- Filesystem/network access, Typst plugins and general data loading.
- Interactive editing, cursor mapping and text selection.

![typst-equations-egui demo](docs/screenshot.png)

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
cargo run --example measure  # renderer-only size/metrics smoke test
cargo run --example svg -- "a^2 + b^2 = c^2"              # print SVG
cargo run --example export -- "a^2 + b^2 = c^2" equation # write .svg and .png
```

## Chemistry with chemformula

The `chemformula` feature embeds the MIT-licensed
[`chemformula`](https://typst.app/universe/package/chemformula) package
(`0.1.3`) and makes its `ch` function available directly in equations:

```rust
let mut renderer = TypstRenderer::with_stix()?;
renderer.paint(ui, r#"ch("CO2 + C -> 2 CO")"#, &RenderOptions::default())?;
```

No `#import "@preview/chemformula..."` is needed, and the embedded package does
not use the network or filesystem. Chemformula is enabled by default:

```toml
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.4.2" }
```

The `chemformula` feature can be disabled by selecting the lean equation feature
explicitly:

```sh
cargo build --no-default-features --features equations
```

Its regex parser has been replaced with a native Rust scanner, so the regex
engine is not required. The default lean build and the chemformula-enabled build
are nearly the same size.

## API

- `TypstRenderer::new(fonts)` — raw OpenType/TrueType bytes. The first font is
  the base math font; further fonts are registered as fallbacks.
- `TypstRenderer::with_stix()` — convenience constructor with the bundled STIX
  Two Math face (feature `stix`, enabled by default).
- `render(math, options)` — returns `RenderedMath { shapes, size, baseline }`.
- `paint(ui, math, options)` — measures, allocates and paints into a `Ui`.
- `render_svg(math, options)` — returns a standalone SVG document. Available in
  every build, including the default equation-only build.
- `render_png(math, options, png_options)` — returns a `PngImage` with encoded
  PNG bytes and pixel dimensions. `PngOptions` controls the pixel scale and the
  background (transparent by default).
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

SVG and PNG exports use `RenderOptions::color` as the text color. `max_width` is
ignored by exports, which keep the equation's natural size.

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
        scale: 2.0,        // 2 pixels per egui point
        background: None,  // transparent
    },
)?;
std::fs::write("equation.png", png.data)?;
```

## Pipeline

```text
equation source
  → wrap in a detached Typst source
  → [equations] eval → direct frame layout (no PagedDocument)
  → [equations] walk frame → ttf-parser glyph outlines → paths
  → [full] Typst page → typst_svg → usvg → paths
  → lyon fills/strokes tessellation
  → one egui::Mesh
  → crop, add padding, translate to (0, 0)
```

The recorded vector paths are also written back out by `render_svg`; `render_png`
rasterizes the triangle mesh with 4×4 supersampling and encodes it with
`fdeflate`. Both exports work in the minimal build.

The default `equations` build evaluates the source, lays out one frame directly,
and walks that frame. It does not construct a `PagedDocument`, uses simple line
breaking, and stores the bundled STIX font zlib-compressed. The `full` feature
restores the vendor stack, ICU line breaking, the SVG backend and the upstream
Typst feature set. Either way, glyphs are vector outlines and there is no font
rasterization after compilation. The SVG backend scales coordinates by `0.75`
because usvg works in 96-DPI pixels while Typst sizes are in points.

For the demo equation, both backends produce identical measurements and
geometry: `238.9×76.0 pt`, baseline `74.0 pt`, `2176` vertices, and a
pixel-identical screenshot.

## Visual quality

- Geometry is in egui points, so it follows the UI scale / `pixels_per_point`.
- Bézier curves are flattened at `0.01pt`; a typical equation uses only a few
  thousand vertices.
- The renderer outputs triangle meshes. Anti-aliasing is the backend's job:
  the examples set `multisampling: 4`. In a 1× screenshot comparison, 8× did
  not visibly improve edges; it may still help on high-DPI displays.
- No raster texture or font atlas is used in the default path.

## What is supported

- Typst equation/math syntax: fractions, roots, scripts, Greek, operators,
  large operators, accents, `text(...)`, alignment, `cases`, matrices and
  multi-line equations.
- Display and inline math.
- Fills, strokes, group opacity and transforms.
- Recoloring without recompiling.
- Fit-to-width scaling of the resulting vector geometry.
- SVG and PNG export of one equation in every build.
- Embedded `chemformula` support, enabled by default.
- Direct frame backend by default; optional SVG backend with the `full` feature.

## Known limitations

These are equation-rendering limitations, not a document-engine roadmap.

- Output is a single-color mesh. Per-element Typst fill colors are replaced by
  `RenderOptions::color` so themes can be switched without recompiling.
- Clip paths, masks, filters, gradients and patterns are **rejected** with
  `Error::Unsupported` rather than approximated. Equations rarely need them.
- Stroke dash patterns are drawn solid, and explicit paint order is approximated
  as fill-then-stroke.
- Color and bitmap glyphs are not supported. Typst math fonts such as STIX are
  expected to be monochrome.
- The `equations` build intentionally omits images, citations/bibliographies,
  HTML export, plugins and general data loading. An equation that calls those
  features is outside the supported scope.
- Raw blocks in the default build render without syntax highlighting, and CMYK
  colors use a naive conversion instead of ICC color management. Both are
  restored by `features = ["full"]`.
- The default build also omits regex selectors and string regex helpers (so
  regex/text show rules are inert), preset `color.map` gradients, package
  manifest loading, datetime formatting, rayon-based parallel layout, most
  non-math element functions, and most built-in show rules. Equations that use
  those features should enable `features = ["full"]`.
- Chemformula is enabled by default. Use `--no-default-features --features
  equations` to build without it.
- The default lean build uses a simple line breaker (spaces, newlines and
  hyphens) instead of ICU/UAX #14. Long text, automatic hyphenation and CJK
  line-breaking should use `features = ["full"]`.
- The lean built-in rule map registers only equation and raw-text rules.
  Text-decoration show rules (underline, overline, strike, highlight, smallcaps,
  sub/sup) are available through `features = ["full"]`.
- `max_width` scales the final vector geometry; it does not re-wrap or
  line-break a formula.
- Compilation is synchronous and cached. There is no async/worker API yet.
- Native is the supported target. The equation path also builds and runs for
  `wasm32-unknown-unknown` through a `wasm-bindgen` wrapper (8.8 MiB optimized
  module, ~8 MiB linear memory in the experiment); no browser or worker
  integration ships yet. See [`docs/wasm-experiment.md`](docs/wasm-experiment.md).
- PNG export is CPU-rasterized, so very large outputs are rejected above
  16,384 px per side or 16,777,216 pixels total.

## Safety and robustness

- The Typst world exposes only one detached source. There is no filesystem,
  network, package or system-font access.
- Equation source is limited to 16 KiB and 64 levels of bracket nesting.
- Tessellation is limited to 1,000,000 vertices per formula.
- The compiled-scene cache is bounded to 64 scenes and approximately 64 MiB.
- Compilation and backend conversion are wrapped in `catch_unwind` at the API
  boundary, so a Typst panic becomes `Error::Panic` instead of unwinding into
  the caller's UI.

## Performance and size

Measured on an AMD Ryzen 5 4600H (x86_64), Rust 1.100.1, optimized release
build. The performance sample uses ten representative formulas; Typst's
process-wide `comemo` cache is cleared before each compile sample.

| operation | p50 | p95 |
| --- | --- | --- |
| compile + tessellate (cache miss) | ~1.2 ms | ~2.1 ms |
| cache hit (recolor + shape clone) | ~0.002 ms | ~0.003 ms |

Example binary sizes with `strip`, fat LTO and `codegen-units = 1`:

| binary | features | `release` | `release-size` |
| --- | --- | --- | --- |
| `basic` / `inline` | default (`equations`, frame) | — | ~14.5 MiB |
| `basic` / `inline` | `full` (SVG) | ~39 MiB | ~29.2 MiB |
| `svg` | `full` | ~31 MiB | ~22.9 MiB |
| `measure` | default (with chemformula) | — | **~5.6 MiB** |
| `measure` | `--features equations` only | — | ~5.5 MiB |
| `measure` | default, extreme build | — | **~4.5 MiB** |

The Typst compiler dominates the binary. Without fat LTO the full examples are
~45 MiB and ~36 MiB. The minimal build removes the HTML, bibliography, image,
plugin, general-loader, SVG, raw-highlighting and ICC color-management stacks
from the equation path. It also omits the regex engine, preset color maps,
datetime formatting, package manifest parsing, rayon-based parallel layout, most
non-math element definitions, and the full built-in rule set. The remaining
size is mostly core Typst math, text shaping, font outlines, page layout for the
auto-sized equation page, and the standard library. A wasm build of the equation-only path was measured after
0.2.0 (before these size cuts): 8.8 MiB optimized module and ~8 MiB linear
memory under Node; see [`docs/wasm-experiment.md`](docs/wasm-experiment.md).

The default build is equation-only. The smallest renderer-only CLI uses the
opt-in size profile:

```sh
cargo build --profile release-size --example measure
```

For the smallest possible native binary, use the extreme build. It requires a
nightly toolchain with `rust-src`, rebuilds `std` with immediate-abort panics,
and uses static relocations plus ICF:

```sh
rustup toolchain install nightly --component rust-src
scripts/size-extreme.sh
```

`panic = "immediate-abort"` removes panic formatting and unwinding machinery.
This mode is for size-focused CLI builds; keep the normal release profile when
you need a panic boundary or conventional unwinding behavior.

For an even smaller CLI, `STRIP_EH_FRAME=1` removes unwind tables after linking.
That drops the extreme build to roughly **4.0 MiB**, at the cost of backtraces
and conventional unwinding metadata:

```sh
STRIP_EH_FRAME=1 scripts/size-extreme.sh
```

`equations` (and therefore the default build) enables the bundled STIX font but
leaves out the full Typst document stack: HTML export, bibliography/citations,
images, plugins, general data loading, raw syntax highlighting, ICC color
management, regex helpers, preset color maps, most non-math element functions
and built-in rules, and the SVG round-trip. It renders directly from Typst
frames to egui
meshes. `measure` is a renderer-only CLI used for size and geometry checks.
`full` restores all of these for parity and debugging.

This minimal path uses vendored, feature-gated Typst crates. It is not
publishable to crates.io as-is; see `docs/continuation-plan.md` and
`docs/size-reduction-plan.md` for the distribution options.

## Distribution

The crate is currently distributed from this Git repository, not crates.io. The
vendored Typst crates are direct path dependencies inside the repository, so a
Git dependency uses the same equation-only fork:

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.4.2" }
```

The default features are equation-only. Add `features = ["full"]` for the
upstream Typst + SVG parity/debug path. Use `default-features = false` and
`TypstRenderer::new(font_bytes)` if you want to supply your own font without the
bundled STIX face.

The path dependencies are what make a downstream Git dependency use the vendored
fork. See [`docs/upstreaming.md`](docs/upstreaming.md) for the upstream feature
plan and `scripts/upstream-diff.sh` for the current patch diffs.

Use the `full` feature for the upstream Typst path and the SVG backend:

```sh
cargo build --profile release-size --features full --example svg
```

`release-size` enables `opt-level = "z"` and `panic = "abort"`, trading some
compile speed for size. With `panic = "abort"`, a Typst panic terminates the
process instead of becoming `Error::Panic`; use the default `release` profile if
you need the panic boundary. Disabling the default `stix` feature also removes
the bundled ~819 KiB math font when you supply your own.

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

## Third-party code

The minimal build vendors modified Typst 0.15.1 crates under Apache-2.0. See
[`vendor/NOTICE.md`](vendor/NOTICE.md) and [`vendor/README.md`](vendor/README.md)
for attribution and a description of the changes.

The `chemformula` feature (enabled by default) embeds
`@preview/chemformula:0.1.3` under the MIT license. Its license and source are in
[`assets/packages/chemformula/`](assets/packages/chemformula/).
