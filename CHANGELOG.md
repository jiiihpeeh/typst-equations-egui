# Changelog

## 0.4.2 — 2026-12-09

- Fixed the embedded chemformula prelude on Windows and other checkouts that
  use CRLF line endings. The internal parser import is now stripped with both
  LF and CRLF. This does not change geometry or default behavior.

## 0.4.1 — 2026-12-09

- Fixed the fontless `--no-default-features` library build. The lean backend and
  its dependencies are now always available, so building without the `equations`
  feature no longer fails. This does not change default builds or geometry.

## 0.4.0 — 2026-12-09

- Reduced the minimal `release-size` renderer from **9.8 MiB** to **5.60 MiB**
  (5,872,056 bytes) by feature-gating more of the vendored Typst stack:
  - Regex selectors and string regex helpers are omitted from the default
    build. `regex()` returns an error, and regex/text show rules are inert
    there. Font coverage regexes are ignored.
  - Preset `color.map` gradients are omitted (the module is empty).
  - Package manifest parsing, datetime formatting/TOML datetime parsing and
    rayon-based parallel layout are omitted by default.
  - The minimal library registers only the elements needed by equations and a
    reduced built-in show-rule set. Most non-math element functions and rules
    are unavailable unless `full` is enabled.
- Added `chemformula` support, enabled by default, that embeds the MIT-licensed
  `@preview/chemformula:0.1.3` package as a source prelude. Equations can call
  `ch(...)` directly without package loading, network access or an explicit
  import. The upstream package's regex-based parser and string helpers were
  replaced with a native Rust scanner, so the regex engine is not required. The
  feature only re-enables the small set of layout/visualize elements chemformula
  needs. It is enabled by default; the chemformula build is 5.60 MiB and the
  equations-only build is 5.54 MiB.
- The default build now uses the lean crate tree and lays out a single frame
  directly, without constructing a `PagedDocument`.
- The bundled STIX font is stored zlib-compressed and decompressed once at
  renderer creation.
- The lean line breaker uses a simple space/newline/hyphen implementation,
  removing ICU segmentation and Unicode property data from the minimal build.
- The lean rule map now registers only equation and raw-text rules; text
  decoration show rules are full-build-only.
- `glidesort` and ICC color assets are full-build-only; the lean build uses the
  standard library sort and a naive CMYK fallback.
- Added `scripts/size-extreme.sh`: a nightly `build-std` + immediate-abort build
  with static relocation and ICF. The renderer-only CLI drops from ~5.5 MiB to
  **4,751,656 B (4.5 MiB)** with identical geometry, or **4,157,576 B (~4.0 MiB)**
  with `STRIP_EH_FRAME=1`. It is an opt-in CLI mode, not part of the normal library
  build.
- The CI size budget is now **6 MiB**. Equation geometry and the `full` build
  are unchanged.

## 0.3.0 — 2026-12-08

- Added `TypstRenderer::render_png` with `PngOptions` (pixel scale and optional
  background) and `PngImage`. PNG is rasterized from the existing vector scene
  with 4×4 supersampling and encoded with `fdeflate`, so it works in the minimal
  build and does not require the `svg-backend` feature.
- `TypstRenderer::render_svg` now works in every build. It serializes the same
  vector paths as the egui renderer instead of requiring Typst's SVG backend, and
  it honors `RenderOptions::color`.
- Added the `export` example, which writes an equation to `.svg` and `.png`.

## 0.2.1 — 2026-12-08

- Minimal default build is now **9.8 MiB** (10,253,368 bytes): raw syntax
  highlighting (`raw-highlighting`) and ICC color management
  (`color-management`) are opt-in via `full`, with unhighlighted raw text and a
  naive CMYK→sRGB fallback in the minimal build. The CI size budget is 10 MiB.
- Added [`docs/wasm-experiment.md`](docs/wasm-experiment.md): the default
  equation-only build compiles and runs for `wasm32-unknown-unknown` through a
  `wasm-bindgen` wrapper (8.8 MiB optimized module, ~8 MiB linear memory,
  identical geometry to native). Integration is not shipped yet.

## 0.2.0 — 2026-12-08

- Equation-only build is now the default (`equations`); `full` opts into the
  upstream Typst stack and SVG backend.
- Direct Typst-frame backend; the SVG backend is optional behind `full` /
  `svg-backend`.
- Vendored, feature-gated Typst 0.15.1 crates with exact pins and a committed
  lockfile.
- `0.01pt` curve flattening, MSAA-enabled examples, and corpus-wide frame/SVG
  parity checks.
- Minimal renderer-only size: **~11.5 MiB** with `release-size` + default
  features.
- CI covers full and equations builds, docs with warnings denied, and a 12 MiB
  size budget.
- crates.io publishing is disabled until the vendored-fork distribution
  strategy is decided.
- Initial experimental equation renderer scaffold (0.1.0).
