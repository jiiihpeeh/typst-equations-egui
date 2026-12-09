# Continuation plan

Status after the `v0.4.2` release.

## Progress

- **Post-0.3.0 size cut:** gated raw syntax highlighting, ICC color management,
  regex, preset color maps, package manifests, datetime formatting and rayon
  parallel layout and most non-math library definitions/rules; the minimal
  renderer is **5.60 MiB** default, 5.54 MiB without chemformula (4.5 MiB extreme). Details in
  [`size-reduction-plan.md`](size-reduction-plan.md).
- **Release hygiene done:** Typst/egui dependencies exact-pinned, `Cargo.lock`
  committed, `vendor/NOTICE.md` added, `publish = false` set, and the merged
  `size-reduction` branch deleted.
- **CI hardening done:** CI now runs full + `equations` clippy/tests, docs with
  warnings denied, and a Linux release-size **6 MiB size budget** using
  `scripts/size.sh`.
- **Frame/SVG parity done:** `frame-backend` forces the direct backend while
  keeping SVG available. A unit test compares size, baseline and vertex count
  across the representative corpus; all cases match exactly.
- **Equation-first defaults done:** `default = ["equations"]`, `full` restores
  the upstream/SVG path, and the crate is version 0.2.0.
- **Export done:** `render_svg` works in every build and `render_png` adds
  dependency-light raster export with `PngOptions`.

## Current state

- **Goal:** render one Typst equation as high-quality vector egui geometry.
- **Public API:** `TypstRenderer::{new, with_stix, render, paint, render_svg,
  render_png}`, `RenderOptions`, `RenderedMath { shapes, size, baseline }`,
  `PngOptions`, `PngImage`.
- **Backends:** direct Typst-frame walking in `equations` builds; SVG + usvg in
  the default/full build. Both were verified to produce identical geometry and
  a pixel-identical demo screenshot.
- **Quality:** `0.01pt` curve flattening, 4× MSAA examples, finite-geometry and
  vertex/index checks, large-size coverage.
- **Size:** minimal renderer-only CLI (`release-size` + `equations` + frame
  backend) is **5.60 MiB** default (5.54 MiB without chemformula, 4.5 MiB extreme). Full `svg` CLI is ~23 MiB; full eframe demos ~30 MiB.
- **Fork:** four vendored Typst crates (`typst`, `typst-library`,
  `typst-layout`, `typst-realize`), pinned to 0.15.1 with feature gates.
- **CI:** Linux/macOS/Windows format, clippy, no-default-features check and full
  tests pass. The latest `main` run is green.
- **Wasm experiment done:** the default equation path builds and runs for
  `wasm32-unknown-unknown` via `wasm-bindgen`; the optimized module is 8.8 MiB
  and linear memory settles at ~8 MiB. See `docs/wasm-experiment.md`.
- **Scope:** README now separates equation-only scope/non-goals from real
  equation-rendering limitations.

## Review findings (resolved)

- [x] **Distribution:** chosen **Git-distributed minimal build + upstreaming**.
  The vendored Typst crates are now direct path dependencies, so a Git consumer
  actually gets the 5.60 MiB fork rather than upstream Typst. `publish = false`
  remains until the forks can be upstreamed or published under new names.
- [x] **Reproducibility:** dependencies exact-pinned, `Cargo.lock` committed,
  `--locked` used in CI.
- [x] **CI:** fontless check, default/equations clippy/tests, full/SVG tests,
  all-features parity tests, docs, and a 6 MiB size budget.
- [x] **Defaults:** `default = ["equations"]`; `full` restores upstream + SVG.
- [x] **Quality parity:** corpus-wide frame/SVG parity test compares size,
  baseline and vertex count.
- [x] **Attribution/branch hygiene:** `vendor/NOTICE.md` added; merged branch
  deleted.

### Remaining gaps

- crates.io publication still requires either upstreamed Typst feature gates or
  renamed fork crates. This is accepted for the current Git-distributed phase.
- `cargo publish` remains intentionally disabled.

## Milestone: 0.2.0 “equation-first and reproducible” — met

1. [x] Default build is the equation-only frame backend (11.5 MiB at 0.2.0,
   now 5.60 MiB default).
2. [x] Typst fork is exact-pinned and reproducible.
3. [x] CI covers default/equations, full and all-features, docs and size.
4. [x] Frame/SVG parity is tested across the corpus.
5. [x] Vendored Typst attribution is explicit.
6. [x] Git distribution is self-contained; publishing is explicitly disabled.

## Workstreams (recommended order)

### A. Release hygiene — P0 (0.5–1 day)

- Pin all direct Typst crates exactly: `=0.15.1` (and the same for egui if
  desired).
- Stop ignoring `Cargo.lock`; commit it. This repo has vendored internals, so a
  lockfile is part of correctness. Use `--locked` in CI.
- Add `vendor/NOTICE.md`:
  - “Contains modified portions of Typst 0.15.1, Apache-2.0”
  - upstream repository/version
  - summary of feature-gating changes
- Add `publish = false` temporarily (or a release checklist gate) until the
  distribution decision is made.
- Delete the merged `size-reduction` branch locally and remotely after CI is
  confirmed green.

### B. CI hardening — P0 (0.5 day)

Add these steps:

- `cargo test --no-default-features --features equations`
- `cargo clippy --no-default-features --features equations --all-targets --
  -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`
- A Linux-only size job:
  - build `--profile release-size --no-default-features --features equations
    --example measure`
  - fail above a small budget, e.g. **6 MiB**
  - print exact bytes/MiB
- Use `--locked` for cargo commands.

### C. Quality parity — P1 (1–2 days)

- Add a `frame-backend` feature that forces the direct frame backend even when
  `svg-backend` is enabled.
- Add a `#[cfg(all(test, feature = "svg-backend", feature = "frame-backend"))]`
  unit test that:
  - renders the full corpus through both backends;
  - compares `size`, `baseline`, vertex count and bounds;
  - asserts exact or near-exact equality.
- Add a high-DPI/visual smoke check (Xvfb screenshot or an `egui_kittest`-style
  golden) if it can be made CI-stable.
- Measure frame vs SVG compile/cache performance and update the README table.

### D. Equation-first defaults — P1 (0.5 day, after A/B/C)

Proposed feature layout:

```toml
default = ["equations"]
equations = ["stix"]                    # minimal frame backend
full = ["stix", "full-typst", "svg-backend"]
full-typst = ["typst/full"]
svg-backend = ["dep:typst-svg", "dep:usvg", "dep:tiny-skia-path"]
```

- `basic` and `inline` keep working under the default.
- The `svg` example and SVG/PNG exports work under the default.
- `cargo test` runs the equation path; `cargo test --all-features` checks the
  full path.
- Bump to `0.2.0` and update README/size table/changelog.
- Document that the full build is a parity/debug option, not the product.

### E. Distribution decision — chosen: Git-distributed minimal + upstreaming

The chosen approach is **option 1**:

- The minimal fork stays in this repository and is distributed via a Git
  dependency.
- Vendored Typst crates are now **direct path dependencies**, not
  `[patch.crates-io]` entries. This matters because Cargo ignores `[patch]` in
  dependencies; path dependencies inside the Git repository are what make a
  downstream Git consumer use the minimal fork.
- `publish = false` keeps the crate off crates.io.
- In parallel, the feature gates can be proposed upstream. If Typst accepts
  them, drop the fork and publish normally.

A downstream dependency looks like:

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.4.2" }
```

Use `features = ["full"]` for the upstream + SVG path, or
`default-features = false` with `TypstRenderer::new(font_bytes)` for a
fontless minimal build.

### F. Sub-10 MiB stretch — P2 — done

- [x] Gate raw syntax highlighting (`syntect`/`two-face`) behind
  `raw-highlighting`, with an unhighlighted raw fallback. **−1.47 MiB**
  (12.07 MB → 10.52 MB).
- [x] Gate ICC color management (`moxcms`) behind `color-management`, with a
  naive CMYK→sRGB fallback. **−0.26 MiB** (10.52 MB → 10.25 MB).
- [x] Gate regex, preset color maps, package manifests, datetime formatting and
  rayon parallel layout. **−1.44 MiB** (10.25 MB → 8.67 MB).
- [x] Add a reduced minimal library and built-in rule set. **−0.84 MiB**
  (8.67 MB → 7.82 MB).
- [x] Result: `measure` is **5.60 MiB (5,872,056 bytes)**, under the 6 MiB
  budget, with default tests/clippy and full-build parity intact.
- [x] Added direct lean frame layout, simple line breaking and compressed STIX
  storage. The remaining stretch option is replacing rustybuzz with a simple
  math shaper; it is a quality risk.

### G. Wasm experiment — P3 — experiment done

- [x] Build the `equations`/frame path for `wasm32-unknown-unknown` and run it
  through a `wasm-bindgen` Node harness.
- [x] Measure size, compile time and memory; results are in
  [`wasm-experiment.md`](wasm-experiment.md) (8.8 MiB optimized module, ~8 MiB
  linear memory, geometry identical to native).
- Remaining integration work (JS/browser wrapper, worker-friendly API, CI) is
  deferred; it does not block native releases.

## Risks

| Risk | Mitigation |
| --- | --- |
| Typst API/version drift breaks the fork | Exact pins + committed lock; one documented rebase process per Typst release |
| Publishing blocks the project | Decide distribution before calling it released on crates.io |
| Default feature switch surprises users | 0.x experimental; document in README/CHANGELOG |
| Quality regression while chasing size | Corpus + frame/SVG parity + screenshot gate |
| Vendored code licensing | Apache-2.0 LICENSE + explicit NOTICE + vendor README |
| CI time grows | Keep the size job Linux-only; use rust-cache |

## Decisions (resolved)

1. **Default build:** `equations` — done.
2. **Distribution:** Git-distributed minimal with direct vendored path
   dependencies, and upstream feature gates in parallel — done.
3. **Size stretch:** done; sub-6 MiB reached at 5.60 MiB default.
4. **Wasm:** experiment completed after 0.2.0; integration deferred.

## Immediate next actions

Done:

1. Commit `Cargo.lock`, exact-pin dependencies, add `vendor/NOTICE.md`.
2. Add the `equations` test/clippy/docs/size CI steps with `--locked`.
3. Delete the merged branch.
4. Switch defaults to `equations` and bump to `0.2.0`.
5. Add frame/SVG corpus parity.
6. Replace `[patch.crates-io]` with self-contained path dependencies for Git
   distribution.

Done after the release:

7. Tagged and published [`v0.2.0`](https://github.com/jiiihpeeh/typst-equations-egui/releases/tag/v0.2.0).
8. Verified a fresh downstream consumer using
   `typst-equations-egui = { git = "...", tag = "v0.2.0" }`: Cargo resolved the
   vendored `typst*` crates from the Git checkout, and the renderer produced
   geometry (`a^2 + b^2 = c^2` → `124.9×24.9 pt`, baseline `22.9 pt`, 640
   vertices).
9. Measured the wasm32 build; see `docs/wasm-experiment.md`.
10. Gated raw highlighting and ICC color management; reached **9.8 MiB**.
11. Released `v0.2.1` with the sub-10 MiB build and the wasm experiment notes.
12. Released `v0.3.0` with SVG/PNG export in every build.
13. Gated regex, color maps, package manifests, datetime formatting and rayon;
    reached **8.3 MiB**.
14. Added a reduced minimal library and rule set; reached **5.54 MiB** (5.60 MiB with chemformula).
15. Released `v0.4.0` with the lean crate backend, chemformula enabled by
    default and the extreme size build.
16. Released `v0.4.1` fixing the fontless no-default-features build.
17. Released `v0.4.2` fixing Windows/CRLF checkouts of the embedded chemformula
    source.

Remaining:

1. Optionally prepare upstream Typst feature-gate patches.
2. Optional regex/string and ICU trims (higher risk; see workstream F).
3. If wasm integration becomes a goal: JS/browser wrapper, worker API and CI.
