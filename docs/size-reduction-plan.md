# Size reduction plan: equation-only Typst

Status: proposal, partially implemented. The minimal equation-only build is now
5.60 MiB default (5.54 MiB without chemformula); the historical baseline below is kept for context.

## Current baseline

Measured on Linux x86_64, Rust 1.100.1, Typst 0.15.1, `strip` + fat LTO +
`codegen-units = 1`:

| binary | `release` | `release-size` |
| --- | ---: | ---: |
| `basic` / `inline` (eframe) | ~39 MiB | ~30 MiB |
| `svg` (renderer-only CLI) | ~31 MiB | ~23 MiB |

`release-size` uses `opt-level = "z"` and `panic = "abort"`. It is opt-in and
does not change generated geometry. The remaining size is dominated by Typst.

### Measured composition (cargo bloat)

`cargo bloat --release --example svg --crates` on an unstripped release build
(37.7 MiB file, 16.7 MiB `.text`). Numbers are approximate `.text` sizes:

| crate | size | category |
| --- | ---: | --- |
| `typst_library` | 4.0 MiB | core Typst |
| `std` | 1.7 MiB | runtime |
| `typst_layout` | 817 KiB | core Typst |
| `citationberg` | 669 KiB | bibliography |
| `wasmi` | 599 KiB | plugins |
| `serde_path_to_error` | 531 KiB | loaders/serde |
| `hayagriva` | 445 KiB | bibliography |
| `hayro_interpret` | 431 KiB | images/SVG/HTML |
| `usvg` | 422 KiB | images/SVG/HTML |
| `wasmparser` | 391 KiB | plugins |
| `regex_automata` | 371 KiB | text/string extras |
| `hayro_syntax` | 335 KiB | images/SVG/HTML |
| `skrifa` | 282 KiB | images/SVG text |
| `rustybuzz` | 267 KiB | text shaping (needed) |
| `typst_eval` | 218 KiB | core Typst |
| `hayro_jbig2` | 216 KiB | images/SVG/HTML |
| `moxcms` | 204 KiB | color management |
| `read_fonts` | 180 KiB | images/SVG text |
| `typst_html` | 176 KiB | HTML export |
| `typst_syntax` | 145 KiB | core Typst |
| `image_webp` | 144 KiB | image decoders |
| `syntect` | 141 KiB | raw highlighting |
| `ttf_parser` | 135 KiB | text shaping (needed) |
| `zune_jpeg` | 126 KiB | image decoders |
| `biblatex` | 122 KiB | bibliography |
| `toml_edit` | 152 KiB | loaders |
| `serde_yaml` | 151 KiB | loaders |
| `ciborium` | 156 KiB | loaders |
| `typst_svg` | 86 KiB | SVG export |
| `typst_realize` | 50 KiB | core Typst |

Takeaways:

- The core equation compiler (typst_library + typst_layout + typst_eval +
  typst_syntax + typst_realize + typst facade) is roughly **5.5 MiB** of
  `.text`; the optional feature stacks are several MiB.
- Bibliography, plugins, loaders, raw highlighting and the image/HTML/SVG
  stack together account for roughly **6–8 MiB** of the unstripped binary.
  This is the main target.
- `serde_path_to_error` is unexpectedly large; it should disappear with the
  data-loading modules.
- `regex_automata` + `regex_syntax` + `aho_corasick` are about 680 KiB and are
  used for string/regex and text coverage features, not required for basic
  equation rendering. Treat as a later optional cut.
- `skrifa`, `read_fonts`, `fontdb` and `usvg` are mostly pulled in by the SVG
  image decoder; removing image support should drop them too.

## Progress

- **2026-12-08 — Phase 2a:** vendored `typst-library` 0.15.1 and feature-gated
  the plugin runtime, data loaders and `lorem`. Minimal `svg` CLI: 23 MiB →
  **22 MiB**. Full and minimal test suites pass.
- **2026-12-08 — Phase 2b:** vendored `typst-layout`, `typst-realize` and
  `typst`; gated HTML export, bibliography/citation rules and image layout.
  Minimal `svg` CLI: 22 MiB → **19 MiB**. Full and minimal tests pass.
- **2026-12-08 — Phase 4:** added the direct frame backend and made the SVG
  backend optional (`svg-backend`). The minimal `equations` build drops
  `typst-svg`, `usvg` (from the equation path) and the SVG round-trip.
  Minimal renderer-only `measure` CLI: 19 MiB → **15.0 MiB**. The frame backend
  matches the SVG backend exactly for the demo (`238.9×76.0 pt`, baseline
  `74.0 pt`, `2176` vertices) and produces a pixel-identical screenshot.
- **2026-12-08 — Phase 2c:** gated bibliography/citation reachability
  (`RefElem`, quote label attributions, cite grouping). Minimal renderer-only
  `measure` CLI: 15.0 MiB → **11.5 MiB**. Full and `equations` tests pass.
- **2026-12-08 — Phase 5a (post-0.2.0):** gated raw syntax highlighting behind
  `raw-highlighting` with an unhighlighted fallback. Minimal `measure`:
  11.5 MiB → **10.0 MiB** (12.07 MB → 10.52 MB).
- **2026-12-08 — Phase 5b (post-0.2.0):** gated ICC color management behind
  `color-management` with a naive CMYK→sRGB fallback. Minimal `measure`:
  10.0 MiB → **9.8 MiB** (10,253,368 bytes).
- **2026-12-08 — Phase 5c (post-0.3.0):** gated the regex engine (selectors,
  string regex helpers and font coverage), preset color maps, rayon-based
  parallel layout, package manifest parsing and datetime formatting/parsing.
  Minimal `measure`: 9.8 MiB → **8.3 MiB** (8,666,016 bytes).
- **2026-12-09 — Phase 5d:** added a reduced minimal library and built-in rule
  set. Only equation-relevant elements are registered, and the rule map keeps
  the equation and text decoration/raw rules. Minimal `measure`: 8.3 MiB →
  **5.60 MiB** (5,872,056 bytes). The CI budget is now **8 MiB**.
- **2026-12-09 — Phase 6 (lean crates):** the default build now uses the lean
  crate tree, evaluates and lays out one frame directly without a
  `PagedDocument`, uses a simple space/newline/hyphen line breaker instead of
  ICU, stores the STIX font zlib-compressed, and leaves `glidesort`/ICC data to
  `full`. Minimal `measure`: 7.4 MiB → **5.60 MiB** (5,872,056 bytes). The CI
  budget is now **6 MiB**.
- **Target C (< 10 MiB) reached and exceeded.** Default and `full`
  tests/clippy pass, and equation geometry is unchanged. Remaining stretch
  options are ICU/hyphenation data and a math-only layout path (higher risk).

## Goal

A renderer-only binary in the **10–14 MiB** range, with a stretch target of
**< 10 MiB**, without changing the public API or lowering visual quality. The
upstream Typst path must remain available behind a feature for parity testing.

## Why a fork is on the table

Typst is monolithic: `typst-library` contains document, bibliography, image,
plugin, PDF, loading and export support in one crate, and its dependencies are
not feature-gated. Linker garbage collection cannot remove reachable code from
`Library::default()`.

The renderer needs only:

- Typst syntax parsing
- evaluation of math and a small amount of code (`text`, colors, symbols)
- math layout
- text shaping and font outlines
- frames, paths, fills, strokes, groups and transforms
- page layout for the auto-sized equation page

It does **not** need documents, headings, lists, tables, figures, bibliography,
citations, images, PDF, HTML, WebAssembly plugins, package loading, syntax
highlighting or general data loading.

## Strategy

### Phase 0 — measurement and guardrails (0.5–1 day)

- Add a `bloat` profile or script and record per-crate sizes with
  `cargo bloat --crates`.
- Add `scripts/size.sh` that builds the renderer-only CLI with
  `--profile release-size` and prints the size.
- Add a size budget to the README. CI can run the size check optionally because
  a release LTO build is slow.
- Add a parity test: render the corpus through the full and minimal paths and
  compare mesh bounds, vertex counts and (optionally) rasterized coverage.

### Phase 1 — fork structure (1 day)

- Vendor the Typst crates that need changes or must agree on the same
  `typst-library` types, pinned to 0.15.1:
  - `vendor/typst/`
  - `vendor/typst-library/`
  - `vendor/typst-layout/`
  - `vendor/typst-realize/`
  - `vendor/typst-eval/`
  - `vendor/typst-html/` (full builds)
  - `vendor/typst-svg/` (full builds)
- Wire them with **direct path dependencies**. `[patch.crates-io]` is ignored in
  dependency manifests, so path deps are what make a downstream Git dependency
  use the minimal fork.
- Add a `full` feature that preserves upstream behavior and an `equations`
  feature that enables the minimal configuration.
- Keep minimal diffs and a `vendor/README.md` with the upstream version and a
  patch list. Include the Apache-2.0 `LICENSE`/`NOTICE`.
- Build both feature sets in CI.

### Phase 2 — feature-gate heavy library modules (3–5 days)

Gate modules and their dependencies in `typst-library`:

| Module / feature | Removes roughly | Needed for equations? |
| --- | --- | --- |
| bibliography + cite | hayagriva, biblatex, citationberg | no |
| plugin | wasmi, wasmparser and wasmi subcrates | no |
| raw syntax highlighting | syntect, two-face, plist, yaml-rust | no |
| loading (`read`, json, yaml, toml, csv, cbor, xml) | serde_json/yaml, toml, csv, ciborium, codex, roxmltree | no |
| image decoders | image, png, gif, webp, tiff, exif, usvg, fontdb, kurbo, moxcms, hayro-syntax, flate2 | no |
| PDF support | PDF assets and marker code | no |
| lorem | lipsum | no |

Keep the *types* that `typst-layout` references (`Image`, PDF marker types,
`TableCell`, etc.) behind small stubs. Remove only the decoding, loading and
registration code. This lets unmodified `typst-layout`/`typst-eval` compile.
If the stubs are insufficient, vendor `typst-layout` as well and feature-gate
the image/PDF layout paths; budget an extra 1–2 days.

Keep: foundations, math, fonts/shaping, text, layout, colors/paths/shapes,
symbols, introspection and the minimal model needed for page/paragraph layout.

Expected: **−6 to −8 MiB**. This is the best effort/impact phase; stop here if
the target is met.

### Phase 3 — drop the HTML path and the `typst` facade (2–3 days)

- Patch `typst-realize` to remove its three `typst-html` references. For paged
  output they can be treated as `false`/no-op.
- Replace `typst::compile::<PagedDocument>` with a local ~100-line
  `compile_paged` implementation using `typst-eval` + `typst-layout`, copied
  from Typst's compile loop.
- Drop the `typst` and `typst-html` dependencies. This should also remove
  `typst-svg` (unless it is kept for the comparison backend), `hayro`, `time`
  and some export-related code.

Expected: **−2 to −4 MiB**.

### Phase 4 — direct frame backend (3–5 days)

Replace the SVG round-trip with direct frame walking:

- Walk `Page::frame.items()`: `Group`, `Text`, `Shape`.
- Convert `TextItem` glyphs to outlines with
  `FontInstance::ttf().outline_glyph` and a lyon path builder.
- Apply group transforms, clip paths, fill/stroke paint and opacity.
- Reuse the existing color-independent scene, LRU cache and tessellation.
- Keep the SVG backend behind a feature for A/B geometry comparisons.

This removes `typst-svg`, `usvg`, `tiny-skia-path`, `base64` and `xmlwriter`,
and eliminates SVG serialization/parsing. It should also improve quality and
first-render latency.

Expected: **−1 to −3 MiB** plus quality/perf gains.

### Phase 5 — optional text/ICU trim (5–10 days)

Only if Phases 2–4 do not reach the target:

- Feature-gate `hypher` and `icu_segmenter`/`icu_provider` in `typst-layout`.
- Keep a simplified line-breaking path for `text()` inside math.
- This risks regressions for long text, CJK and non-Latin content; keep it
  behind a separate feature and test the corpus plus `text(...)` cases.

Expected: **−1 to −4 MiB**. High risk relative to benefit.

### Phase 6 — math-only subset (research, 2–6 weeks)

Extract only math layout + a minimal evaluator/foundation set, vending the math
layout from `typst-layout` and a small subset of `typst-library`. This could
reach **4–6 MiB**, but it is effectively a separate engine and a large
maintenance commitment. Only pursue if the target is below 8 MiB.

## Distribution and publishing

The chosen distribution is a **Git-distributed minimal build with direct path
dependencies**. Path dependencies inside the repository are resolved by Cargo for
downstream Git consumers, so they get the same equation-only fork.

It is still **not publishable to crates.io as-is**: `cargo publish` does not
allow the path dependencies, and fork-only features do not exist in the
crates.io Typst releases. Options for a future published build:

1. **Git-only minimal build.** Keep the fork for apps that depend on the Git
   revision; optionally publish a full upstream-compatible variant separately.
   Lowest effort, but crates.io consumers do not get the smaller binary.
2. **Publish the patched crates under new names** (for example
   `typst-equations-library`, `typst-equations-realize`) with Apache-2.0
   attribution and a clear "minimal fork of Typst" description, then depend on
   those. Publishable, but adds two or more crates to maintain and may confuse
   users.
3. **Upstream the feature gates.** If Typst accepts an `equations`/minimal
   feature set, no fork is needed and the crate publishes normally. Best
   long-term outcome.

Recommended sequence: prototype with option 1, try option 3 in parallel, and
only fall back to option 2 if the size win is large and the project needs a
crates.io release of the minimal build.

## Vendor layout and maintenance

```text
vendor/
  typst/
  typst-library/
  typst-layout/
  typst-realize/
  typst-eval/
  typst-html/
  typst-svg/
  README.md          # upstream version, patch list, license
  NOTICE.md
```

- Use direct path dependencies between the vendored crates and from the root
  package.
- Keep changes feature-gated and as small as possible.
- Track upstream Typst releases with one fork branch per release; rebase the
  patches rather than merging arbitrary upstream changes.
- Try to upstream the feature gates. If accepted, delete the fork.
- Include upstream Apache-2.0 license/NOTICE and document the modifications.

## Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Optional crates are already dropped by linker GC, so savings are small | Measure with `cargo bloat` before each phase; skip phases that do not pay off |
| Feature-gating `typst-library` breaks downstream Typst crates | Keep type definitions and public APIs; gate only registrations, decoders and optional dependencies |
| Removing HTML/PDF/images changes behavior | Keep a `full` feature and run corpus/visual parity tests against it |
| Removing ICU/hyphenation harms text layout | Separate opt-in feature; test long text, CJK and mixed equations |
| Vendored Typst code drifts from upstream | Pin 0.15.1, keep one branch per release, minimal feature-gated diffs, try upstreaming |
| Licensing/attribution mistakes | Include Apache-2.0 LICENSE/NOTICE and record modifications in `vendor/README.md` |
| Frame backend misses color fonts, clips or transforms | Compare against the SVG backend on the corpus; reject unsupported cases explicitly |
| Larger repository and slower builds | Vendor only modified crates; keep a fast full-feature CI path separate from minimal builds |

## Validation

For every phase:

- `cargo test --all-features` (full path) and
  `cargo test --no-default-features --features equations`.
- Corpus render parity against the previous backend: finite geometry, bounds,
  vertex counts and visual screenshots.
- Font fallback, display/inline, baseline, `max_width`, cache and error tests.
- A size table in the README with the exact command used.

## Targets and go/no-go

| Target | Phases | Expected CLI size | Recommendation |
| --- | --- | ---: | --- |
| A | 2 | 16–18 MiB | low risk; do this first |
| B | 2 + 3 + 4 | 11–14 MiB | recommended stopping point |
| C | B + 5 | 9–12 MiB | only if text quality is preserved |
| D | 6 | 4–8 MiB | separate research decision |

Quality remains the hard constraint. If a phase cannot preserve the corpus and
visual output, revert it rather than accepting a smaller but worse renderer.

## Recommendation

Start with **Phase 2** because it has the best effort/impact ratio and does not
touch the visible pipeline. The bloat data suggests it can reach roughly
16–18 MiB. If that is enough, stop and keep the renderer simple. If the target is
lower, proceed with **Phase 3** (remove HTML and the `typst` facade) and
**Phase 4** (direct frame backend), which together should land around 11–14 MiB
and also improve quality and first-render latency.

Do **not** start Phase 6 (math-only rewrite) unless the target is below 8 MiB
and maintaining a separate math engine is explicitly acceptable. The equation
renderer is already quality-first; a smaller but less faithful engine is not a
good trade for GUI use.

## Immediate next actions

1. Finish the `cargo bloat` baseline and record the top crates/functions.
2. Add the size script and baseline table.
3. Vendor `typst-library` and gate the lowest-risk modules first: plugin,
   loading, bibliography and raw highlighting.
4. Measure. Then gate image decoders and PDF support.
5. Proceed to Phase 3/4 only if needed by the target.
