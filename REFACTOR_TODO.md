# Lean renderer refactor TODO

Status: **Phase 1 complete; Phase 4 target exceeded; extreme build at 4.5 MiB**.
The default build uses the lean crate tree, lays out one frame directly without
a `PagedDocument`, uses simple line breaking, and stores the STIX font
zlib-compressed. `full` uses the vendor stack. Chemformula is enabled by default and works through both crate trees.

Goal: build a dedicated lean equation renderer under `crates/`, using
`vendor/` as a frozen reference implementation and keeping the current
`full` build as the parity/debug backend.

## Product goal

This project is **not** a general Typst compiler. Feature parity with Typst is
not a goal.

The goal is:

- High-quality vector math rendering for GUI applications.
- One equation or small math fragment at a time.
- Fast, bounded compilation and a small binary.
- Correct glyph outlines, math layout, baselines, colors, SVG and PNG.
- Optional support for a small set of pure-Typst helper packages.

The `full` build exists only as a reference/parity backend for development. It
can keep features that the lean GUI path intentionally omits. The lean path
should be optimized for rendering quality and GUI integration, not for document
compilation.

## Current baseline

Default `release-size` renderer, commit `b9037fa`:

| metric | value |
| --- | ---: |
| file size | **7,825,000 B (7.50 MiB)** |
| `.text` | 2.66 MB |
| `.rodata` | 3.32 MB |
| `.rela.dyn` + `.data.rel.ro` | 1.04 MB |
| `.eh_frame` + header | 0.69 MB |

Largest remaining `.text` crates:

| crate | approx |
| --- | ---: |
| `typst_library` | 2.6 MiB |
| `typst_layout` | 593 KiB |
| `std` | 688 KiB |
| `rustybuzz` | 263 KiB |
| `typst_eval` | 202 KiB |
| `ttf_parser` | 127 KiB |
| `typst_syntax` | 117 KiB |
| `comemo` | 65 KiB |
| `lyon_tessellation` | 58 KiB |

The remaining cost is mostly the **compile and page-layout path**, not
individual feature stacks. Rendering one equation still constructs a
`PagedDocument` and runs page/document/grid layout.

## Target

- Source-only target: **5.5–6.5 MiB**.
- Optional extreme link mode: **4.0–5.0 MiB**.
- Default build: lean path.
- `full` build: vendor/upstream path, used for parity and debugging.
- Preserve equation geometry, baseline, SVG, PNG, cache and error behavior.

## Repository layout

```text
typst-egui/
├── Cargo.toml                 # root package + workspace
├── src/                       # public crate: TypstRenderer, Scene, SVG/PNG
├── crates/
│   ├── typst-lean/            # facade: lean compile pipeline
│   ├── typst-lean-library/    # trimmed copy of vendor/typst-library
│   ├── typst-lean-layout/     # trimmed copy of vendor/typst-layout
│   ├── typst-lean-realize/    # trimmed copy of vendor/typst-realize
│   └── typst-lean-eval/       # trimmed copy of vendor/typst-eval
├── docs/
│   ├── lean-patches.md        # intentional differences from vendor
│   └── lean-render-plan.md    # this file may move here later
└── vendor/                    # frozen reference + full backend
    ├── typst/
    ├── typst-library/
    ├── typst-layout/
    ├── typst-realize/
    ├── typst-eval/
    ├── typst-svg/
    └── typst-html/
```

Rules:

- `vendor/` is **not** a workspace member.
- `vendor/` stays at the Typst 0.15.1 fork and powers `full`.
- Lean crates are new copies and may diverge substantially.
- Do not delete or move vendor code as part of the lean refactor.

## Crate naming

| directory | package | lib name |
| --- | --- | --- |
| `crates/typst-lean` | `typst-lean` | `typst_lean` |
| `crates/typst-lean-library` | `typst-lean-library` | `typst_lean_library` |
| `crates/typst-lean-layout` | `typst-lean-layout` | `typst_lean_layout` |
| `crates/typst-lean-realize` | `typst-lean-realize` | `typst_lean_realize` |
| `crates/typst-lean-eval` | `typst-lean-eval` | `typst_lean_eval` |

All lean crates:

- `publish = false`
- Apache-2.0 license
- Typst attribution/NOTICE retained
- Internal version such as `0.1.0`

## Macro and import compatibility

Typst macros expand to `::typst_library::...` paths.

Required:

- Keep `extern crate self as typst_library;` in
  `crates/typst-lean-library/src/lib.rs`.
- In lean sibling crates, alias the dependency:

```toml
[dependencies.typst-library]
package = "typst-lean-library"
path = "../typst-lean-library"
```

This preserves existing `use typst_library::...` imports and macro expansion
without rewriting generated paths.

Because the lean library's real lib name is `typst_lean_library`, it can coexist
with the vendor `typst_library` in `--all-features` builds.

## Workspace and feature model

Root `Cargo.toml`:

```toml
[workspace]
members = [".", "crates/*"]
resolver = "2"
```

Proposed features:

```toml
[features]
default = ["equations"]
equations = ["stix", "dep:typst-lean"]
full = ["stix", "dep:typst", "dep:typst-svg", "dep:usvg", "dep:tiny-skia-path"]
```

Backend selection:

- `full` enabled: use vendor stack.
- otherwise: use `typst-lean`.
- `--all-features`: vendor selected, lean still compiled for parity tests.

## Backend boundary

The root crate must stop assuming vendor types in `engine.rs`, `world.rs` and
`frame.rs`.

Recommended lean facade output:

```rust
pub struct LeanOutput {
    pub ops: Vec<DrawOp>,
    pub size: Vec2,
    pub baseline: f32,
}

pub enum DrawOp {
    Fill {
        path: lyon_tessellation::path::Path,
        rule: FillRule,
        alpha: f32,
    },
    Stroke {
        path: lyon_tessellation::path::Path,
        width: f32,
        alpha: f32,
        // cap, join, miter
    },
}
```

The lean facade returns a neutral draw list. The root crate feeds it into the
existing `SceneBuilder`, SVG exporter, PNG rasterizer and cache.

The lean facade should own its `World` implementation and font loading. The root
renderer passes font bytes and equation source into it.

Keep the existing vendor `frame_to_scene` path for the `full` backend.

---

# Phases

## Phase 0 — Workspace scaffolding

No size goal. Must preserve the current 7.5 MiB baseline and full tests.

- [x] Add `[workspace]` to root `Cargo.toml` with `members = ["crates/*"]`
      (the root package is included automatically).
- [x] Copy `vendor/typst-library` → `crates/typst-lean-library`.
- [x] Copy `vendor/typst-layout` → `crates/typst-lean-layout`.
- [x] Copy `vendor/typst-realize` → `crates/typst-lean-realize`.
- [x] Copy `vendor/typst-eval` → `crates/typst-lean-eval`.
- [x] Copy `vendor/typst` → `crates/typst-lean`.
- [x] Rename each package and lib target.
- [x] Add dependency aliases so `typst_library` paths resolve inside lean crates.
- [x] Keep lean copies otherwise untouched except removing HTML wiring from
      the lean facade and realize crate.
- [x] Add root optional dependency for `typst-lean` and a `lean` feature.
- [x] Make `full` use the vendor stack; default uses lean.
- [x] Add `scripts/lean-diff.sh` to diff lean crates against `vendor/`.
- [x] Add `docs/lean-patches.md`.
- [x] Add a vendor/lean frame parity harness:
  - [x] measured size
  - [x] baseline
  - [x] vertex and index counts
  - [ ] SVG output (covered separately by existing render tests)
  - [ ] PNG pixels or coverage (covered separately by existing render tests)
- [x] Verify default and full builds both pass.
      Default tests, full tests, all-features tests, `cargo check
      --workspace --all-features`, and the current size gate pass.

Acceptance:

- [x] Default build renders the corpus identically to the previous path.
- [x] `full` tests pass.
- [x] Size remains approximately 7.5 MiB (7,826,048 bytes).

## Phase 1 — Lean compile facade and direct math layout

Estimated saving: **0.3–0.6 MiB**.

- [x] Add `compile_frame` to `crates/typst-lean` and use it in the lean engine.
- [x] Evaluate the source and lay it out directly into a frame.
- [x] Use lean frame layout for block and inline equations.
  - Direct `math::layout_equation_*` specialization is still future work.
- [x] Avoid `PagedDocument` in the lean path.
- [x] Avoid page/document/grid layout in the lean path.
- [x] Use the existing flow layout with a fixed large region.
- [ ] Build `LeanOutput` as a neutral draw list. (Currently returns a frame.)
- [x] Switch the renderer to the lean backend for non-full builds.
- [x] Keep vendor `PagedDocument` path for `full`.
- [x] Validate multiline equations, alignment, matrices, cases and limits.
- [x] Check cache behavior and first-render performance.

Acceptance:

- [x] Parity harness passes for the current frame path.
- [x] No dependence on `PagedDocument` in the lean path.
- [x] Size gate: **≤ 7.1 MiB** (currently 5,872,056 B / 5.60 MiB default).

Current Phase 1 result: the lean path evaluates the source, realizes it, and
lays out a single frame through `typst_lean::compile_frame`. The page baseline
is preserved as `frame.height()`, which matches the previous auto-page
baseline. Vendor/lean frame parity passes across the corpus. The remaining
Phase 1 size gate (7.1 MiB) is not yet met.

Decision gate:

- If block equations cannot work without significant page/flow layout, stop
  after this phase and keep the current 7.5 MiB renderer.

## Phase 2 — Trim lean library and layout copies

Estimated saving: **0.2–0.4 MiB**.

- [ ] Remove non-math model layout:
  - [ ] lists, enums, terms
  - [ ] tables and grids
  - [ ] figures, headings, footnotes, outlines
  - [ ] quote, reference, link, bibliography remnants
- [ ] Remove PDF, HTML and unused introspection code from lean copies.
- [ ] Remove unused shape and text-decoration implementations.
- [ ] Keep only layout needed by math:
  - [ ] paragraph/block basics if required
  - [ ] inline shaping
  - [ ] math layout
  - [ ] minimal page/region handling if still required
- [x] Compile out full built-in rule registration rather than relying on linker
      garbage collection. The lean map keeps equation and raw-text rules only.
- [ ] Remove unused global definitions from lean library.
- [ ] Let compiler errors identify dead modules and dependencies.

Acceptance:

- [ ] Corpus and `full` tests pass.
- [x] Size gate: **≤ 6.8 MiB** (met at 5.60 MiB default).

## Phase 3 — Specialized shaping and line breaking

Estimated saving: **0.2–0.4 MiB** text plus data.

### Shaping

- [ ] Add simple math shaper:
  - [ ] `ttf-parser` cmap lookup
  - [ ] advance widths
  - [ ] optional kerning
  - [ ] one glyph per codepoint
  - [ ] fallback fonts
- [ ] Keep `rustybuzz` for `full` and complex scripts.
- [ ] Test Greek, accents, scripts, operators, text, matrices, cases.

### Line breaking

- [x] Add simple breakpoint fallback:
  - [x] spaces
  - [x] newlines
  - [x] hyphens
- [x] Remove ICU segmenter and ICU data from the lean path.
- [x] Gate `hypher` and ICU behind `complex-linebreak` / `full`.
- [x] Document degraded CJK/long-text behavior in the lean build.

Acceptance:

- [ ] Corpus and text cases pass.
- [x] Size gate: **≤ 6.4 MiB** (met at 5.54 MiB; shaping still uses rustybuzz).

## Phase 4 — Font and static data slimming

Estimated saving: **0.3–0.8 MiB** rodata.

Options in order:

- [x] Compress the embedded STIX font and decompress once at renderer creation.
- [ ] Or generate a STIX subset covering Typst math symbols and common text.
- [ ] Keep full font under a `full-font` feature.
- [x] Audit `typst-assets`; ICC/ICU assets are full-build-only.
- [ ] Audit codex symbol tables for unnecessary coverage.
- [ ] Add glyph coverage tests.

Acceptance:

- [ ] No missing glyphs in corpus.
- [ ] Missing-glyph behavior documented and tested.
- [x] Size gate: **≤ 6.0 MiB** (met at 5.60 MiB default).

## Phase 5 — Optional extreme link mode

Separate from the normal library build. Do not make this the default.

- [x] Add `scripts/size-extreme.sh`.
- [x] Static relocation and `-no-pie`.
- [x] `--icf=all`.
- [x] Optional `.eh_frame` stripping via `STRIP_EH_FRAME=1` (reduces the extreme build to ~3.9 MiB).
- [x] Document safety and platform constraints.

Expected additional saving: roughly **1.5 MiB**.

Acceptance:

- [x] Binary runs and renders correctly (`238.9×76.0 pt`, baseline `74.0 pt`, 2176 vertices).
- [x] Size recorded separately: **4,751,656 B (4.5 MiB)**, or 4,157,576 B
      (~4.0 MiB) with `STRIP_EH_FRAME=1`.

## Phase 6 — CI, docs and release

- [ ] CI formats and lints the workspace, including lean crates.
- [ ] CI tests:
  - [ ] default lean backend
  - [ ] full vendor backend
  - [ ] all-features parity build
- [ ] Lower the size budget gradually:
  - [ ] 7 MiB after Phase 1
  - [ ] 6.5 MiB after Phase 2/3
  - [ ] 6 MiB after Phase 4
- [ ] Update README size table and feature description.
- [ ] Update CHANGELOG.
- [ ] Update `vendor/README.md` and `docs/lean-patches.md`.
- [ ] Document lean-build omissions:
  - [ ] most non-math element functions/rules
  - [ ] regex helpers
  - [ ] preset color maps
  - [ ] package manifests
  - [ ] datetime formatting
  - [ ] parallel layout
  - [ ] complex shaping and ICU line breaking
- [ ] Confirm `publish = false` on internal lean crates.

## Size targets

| milestone | estimated size |
| --- | ---: |
| current | 5.60 MiB |
| Phase 0: workspace + lean copies | ~7.50 MiB |
| Phase 1: direct frame layout | ~5.6 MiB (reached) |
| Phase 2/3/4: lean trims, simple linebreak, compressed font | **5.60 MiB (reached)** |
| Phase 3: simple shaping/linebreak | ~6.0–6.4 MiB |
| Phase 4: font/data slimming | ~5.3–6.0 MiB |
| Phase 5: extreme build (build-std + immediate-abort + static/ICF) | **4.5 MiB (4.0 MiB with `STRIP_EH_FRAME=1`)** |

## Risks and mitigations

| risk | mitigation |
| --- | --- |
| Lean crates drift too far from vendor | Diff script, patch notes, rebase only intentional changes |
| Macros assume `::typst_library` | Dependency aliasing and `extern crate self as typst_library` |
| Block math depends on page/flow layout | Phase 1 spike; stop there if unavoidable |
| Geometry or baseline changes | Corpus parity gate before trimming |
| Text shaping quality regresses | Keep rustybuzz in `full`; test text-heavy cases |
| CJK or line breaking regresses | Require `full` for those cases; document |
| Font subset misses glyphs | Coverage tests; keep full font fallback |
| All-features build gets ambiguous types | Distinct lib names plus dependency aliases |
| Workspace build/test time grows | Keep lean crates small; cache CI |

## Optional package support: chemformula

Checked against `@preview/chemformula:0.1.3`.

- It is a **pure Typst package**, not a plugin or native extension.
- MIT licensed, 7.72 kB archive, minimum Typst 0.13.1.
- It compiles correctly with Typst 0.15.1 (verified with the Typst CLI).
- It uses the package entrypoint `export.typ`, which imports local package files
  under `src/`.
- Upstream relies heavily on:
  - `eval(..., mode: "math")`
  - `regex(...)` and the regex overloads of `str.replace`, `str.trim`,
    `str.starts-with` and `str.ends-with`
  - `box`, `stack`, `line`, `align` and math `stretch`
  - `sym`, `text`, `std.type`, arrays/dicts and string helpers
- The regex parser/helpers have been replaced with a native Rust scanner, so the
  package no longer requires the regex engine.

Conclusion: **implemented as a default-on `chemformula` feature**.

Implemented work:

- [x] Vendor the package source under `assets/packages/chemformula/`.
  - `typst.toml`, `export.typ`, `src/*.typ`, README and MIT LICENSE included.
- [x] Bake it in as a concatenated source prelude instead of adding a package
      loader:
  - `src/chemformula.rs` joins `parser.typ` and `chemformula.typ`.
  - The internal `#import "parser.typ": *` is removed.
  - `engine.rs` prepends the prelude to the generated equation source.
  - No package paths, manifest parsing, network or filesystem access.
- [x] Replace chemformula's regex-based parser and string helpers:
  - [x] `vendor/typst-library/src/foundations/chemformula.rs` provides native
        tokenization and string operations.
  - [x] `assets/packages/chemformula/src/parser.typ` is now a thin wrapper.
  - [x] `assets/packages/chemformula/src/chemformula.typ` no longer uses regex.
  - [x] Mirrored the native module into `crates/typst-lean-library/`.
- [x] Re-enable only the layout/visualize definitions used by chemformula:
  - `box`, `stack`, `align`
  - `line` and `stroke`
- [x] Verify the lean crate tree can compile the embedded package:
  - `crates/typst-lean/tests/chemformula.rs`
- [x] `ch(...)` is available directly in equations; no import is required.
- [x] Add smoke tests for formulae, charges, isotopes, reactions, bonds and
      states in `tests/chemformula.rs`.
- [x] Measure the size cost separately.

Measured size:

| build | size |
| --- | ---: |
| default (chemformula) | 5,872,056 B (5.60 MiB) |
| `--features equations` only | 5,812,944 B (5.54 MiB) |

The feature costs about **+59 KiB**, mostly the restored layout machinery and
the small native parser. No regex engine is pulled in.

A more general embedded-package mechanism remains future work.

## typed-scores (not compatible with the lean path)

Checked against `@preview/typed-scores:0.7.0`.

Unlike chemformula, this package is **not a small pure-Typst prelude**:

- It ships a **480 kB WASM plugin** (`src/plugin.wasm`) written in Rust.
  The upstream plugin source is ~209 kB of Rust.
- It depends on `@preview/cetz:0.5.3` plus `@preview/oxifmt:1.0.0`.
  CeTZ itself ships a **399 kB WASM core** and uses `regex`.
- It loads Bravura glyph SVGs with `read(...) + image(bytes(svg))`.
- The archive is ~322 kB; the expanded Typst source plus assets is ~1.4 MB.
- It depends on document-level content (`#score(...)`), not a single math
  expression, and uses CeTZ drawing primitives.

Consequences for this crate:

- The lean path deliberately disables plugins, general loading, images/SVG and
  most layout/draw primitives. typed-scores needs all of them.
- The renderer's frame/SVG scene conversion rejects image nodes and many drawing
  constructs, so embedded Bravura glyphs would need a new vectorization path.
- The public API renders one equation, not a document. A score needs a new
  content-rendering entry point.

Decision: **deferred; not planned.** Do not bake typed-scores into the default
or lean equation path unless it is explicitly requested later.

If ever revisited, a separate `typed-scores` feature would require:

- [ ] Add a raw Typst-content render API (not just `$...$` math).
- [ ] Embed typed-scores, CeTZ and oxifmt sources plus their WASM files.
- [ ] Add package file-tree resolution for imports, `read` and `plugin`.
- [ ] Enable plugin runtime, loading, image/SVG decoding and regex.
- [ ] Vectorize Bravura SVG glyph images or render them through the full backend.
- [ ] Add CeTZ draw/layout support to the scene conversion.
- [ ] Measure size separately; expect a multi-MiB increase.

This is a music-engraving/document-rendering project, not a feature that fits
the lean equation renderer. The practical option today is to render scores with
the `full` backend or external Typst, not with the lean path.

## Recommended order

1. Phase 0 and Phase 1 only.
2. Measure and run parity.
3. Continue with Phases 2–4 only if Phase 1 preserves geometry and reaches
   roughly 7 MiB or lower.
4. Treat Phase 5 as a separate optional release artifact, not part of the
   normal build.
