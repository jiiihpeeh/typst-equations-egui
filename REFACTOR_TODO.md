# Lean renderer refactor TODO

Status: **planning**. No lean crates have been created yet.

Goal: build a dedicated lean equation renderer under `crates/`, using
`vendor/` as a frozen reference implementation and keeping the current
`full` build as the parity/debug backend.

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

- [ ] Add `[workspace]` to root `Cargo.toml` with `members = [".", "crates/*"]`.
- [ ] Copy `vendor/typst-library` → `crates/typst-lean-library`.
- [ ] Copy `vendor/typst-layout` → `crates/typst-lean-layout`.
- [ ] Copy `vendor/typst-realize` → `crates/typst-lean-realize`.
- [ ] Copy `vendor/typst-eval` → `crates/typst-lean-eval`.
- [ ] Copy `vendor/typst` → `crates/typst-lean`.
- [ ] Rename each package and lib target.
- [ ] Add dependency aliases so `typst_library` paths resolve inside lean crates.
- [ ] Keep lean copies otherwise untouched.
- [ ] Add root optional dependencies for `typst-lean` and vendor `typst`.
- [ ] Make `full` use the vendor stack; default uses lean.
- [ ] Add `scripts/lean-diff.sh` to diff lean crates against `vendor/`.
- [ ] Add `docs/lean-patches.md`.
- [ ] Add corpus parity harness comparing lean and full:
  - [ ] measured size
  - [ ] baseline
  - [ ] vertex and index counts
  - [ ] SVG output
  - [ ] PNG pixels or coverage
- [ ] Verify default and full builds both pass.

Acceptance:

- [ ] Default build renders the corpus identically to the current path.
- [ ] `full` tests pass.
- [ ] Size remains approximately 7.5 MiB.

## Phase 1 — Lean compile facade and direct math layout

Estimated saving: **0.3–0.6 MiB**.

- [ ] Add `compile_lean` to `crates/typst-lean`.
- [ ] Evaluate equation source and realize only the math/fragment path.
- [ ] Call lean math layout directly:
  - [ ] block equation path
  - [ ] inline equation path
- [ ] Avoid `PagedDocument` where possible.
- [ ] Avoid `pages`, `document` and `grid` layout.
- [ ] If block math still needs flow/region support, isolate the minimum.
- [ ] Build `LeanOutput` as a neutral draw list.
- [ ] Switch `src/engine.rs` to the lean backend for non-full builds.
- [ ] Keep vendor `PagedDocument` path for `full`.
- [ ] Validate multiline equations, alignment, matrices, cases and limits.
- [ ] Check cache behavior and first-render performance.

Acceptance:

- [ ] Parity harness passes.
- [ ] No dependence on `PagedDocument` in the lean path.
- [ ] Size gate: **≤ 7.1 MiB**.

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
- [ ] Compile out full built-in rule registration rather than relying on linker
      garbage collection.
- [ ] Remove unused global definitions from lean library.
- [ ] Let compiler errors identify dead modules and dependencies.

Acceptance:

- [ ] Corpus and `full` tests pass.
- [ ] Size gate: **≤ 6.8 MiB**.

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

- [ ] Add simple breakpoint fallback:
  - [ ] spaces
  - [ ] newlines
  - [ ] optional hyphen breaks
- [ ] Remove ICU segmenter and ICU data from lean path.
- [ ] Gate `hypher` behind `full`.
- [ ] Document degraded CJK/long-text behavior in the lean build.

Acceptance:

- [ ] Corpus and text cases pass.
- [ ] Size gate: **≤ 6.4 MiB**.

## Phase 4 — Font and static data slimming

Estimated saving: **0.3–0.8 MiB** rodata.

Options in order:

- [ ] Compress the embedded STIX font and decompress once at renderer creation.
- [ ] Or generate a STIX subset covering Typst math symbols and common text.
- [ ] Keep full font under a `full-font` feature.
- [ ] Audit `typst-assets`; remove unused HTML/MathML/PDF/image data.
- [ ] Audit codex symbol tables for unnecessary coverage.
- [ ] Add glyph coverage tests.

Acceptance:

- [ ] No missing glyphs in corpus.
- [ ] Missing-glyph behavior documented and tested.
- [ ] Size gate: **≤ 6.0 MiB**.

## Phase 5 — Optional extreme link mode

Separate from the normal library build. Do not make this the default.

- [ ] Add `scripts/size-extreme.sh`.
- [ ] Static relocation and `-no-pie`.
- [ ] `--icf=all`.
- [ ] Optional `.eh_frame` stripping for `panic=abort`.
- [ ] Document safety and platform constraints.

Expected additional saving: roughly **1.5 MiB**.

Acceptance:

- [ ] Binary runs and renders correctly.
- [ ] Size recorded separately from normal build.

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
| current | 7.50 MiB |
| Phase 0: workspace + lean copies | ~7.50 MiB |
| Phase 1: direct math layout | ~6.8–7.1 MiB |
| Phase 2: trimmed lean crates | ~6.4–6.8 MiB |
| Phase 3: simple shaping/linebreak | ~6.0–6.4 MiB |
| Phase 4: font/data slimming | ~5.3–6.0 MiB |
| Phase 5: extreme link mode | ~4.0–5.0 MiB |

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

## Recommended order

1. Phase 0 and Phase 1 only.
2. Measure and run parity.
3. Continue with Phases 2–4 only if Phase 1 preserves geometry and reaches
   roughly 7 MiB or lower.
4. Treat Phase 5 as a separate optional release artifact, not part of the
   normal build.
