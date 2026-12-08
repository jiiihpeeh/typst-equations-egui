# Continuation plan

Status after the size-reduction merge (`main` at `443006f`).

## Progress

- **Release hygiene done:** Typst/egui dependencies exact-pinned, `Cargo.lock`
  committed, `vendor/NOTICE.md` added, `publish = false` set, and the merged
  `size-reduction` branch deleted.
- **CI hardening done:** CI now runs full + `equations` clippy/tests, docs with
  warnings denied, and a Linux release-size **12 MiB size budget** using
  `scripts/size.sh`.
- **Frame/SVG parity done:** `frame-backend` forces the direct backend while
  keeping SVG available. A unit test compares size, baseline and vertex count
  across the representative corpus; all cases match exactly.
- **Equation-first defaults done:** `default = ["equations"]`, `full` restores
  the upstream/SVG path, and the crate is version 0.2.0.

## Current state

- **Goal:** render one Typst equation as high-quality vector egui geometry.
- **Public API:** `TypstRenderer::{new, with_stix, render, paint, render_svg}`,
  `RenderOptions`, `RenderedMath { shapes, size, baseline }`.
- **Backends:** direct Typst-frame walking in `equations` builds; SVG + usvg in
  the default/full build. Both were verified to produce identical geometry and
  a pixel-identical demo screenshot.
- **Quality:** `0.01pt` curve flattening, 4× MSAA examples, finite-geometry and
  vertex/index checks, large-size coverage.
- **Size:** minimal renderer-only CLI (`release-size` + `equations` + frame
  backend) is **11.5 MiB**. Full `svg` CLI is ~23 MiB; full eframe demos ~30 MiB.
- **Fork:** four vendored Typst crates (`typst`, `typst-library`,
  `typst-layout`, `typst-realize`), pinned to 0.15.1 with feature gates.
- **CI:** Linux/macOS/Windows format, clippy, no-default-features check and full
  tests pass. The latest `main` run is green.
- **Scope:** README now separates equation-only scope/non-goals from real
  equation-rendering limitations.

## Review findings

### 1. crates.io publication is currently blocked

`cargo publish --dry-run` fails:

```text
package `typst-equations-egui` depends on `typst` with feature `full`
but `typst` does not have that feature
```

Reasons:

- `[patch.crates-io]` only applies to this workspace; it is stripped from the
  published manifest.
- Fork-only features (`typst/full`, `typst-library/full`, etc.) do not exist in
  the crates.io releases.
- The minimal build therefore cannot be published as-is.

This is a **product decision**, not a code bug. Options are in the distribution
section below. Until decided, the crate should not be published.

### 2. Reproducibility is weaker than it should be

- `Cargo.lock` is gitignored.
- Typst crates use caret versions (`"0.15.1"`), while the vendored copies are
  exactly 0.15.1.
- A future 0.15.x release could resolve incompatible transitive Typst crates.

### 3. CI does not test the feature users care about most

- CI checks `cargo check --no-default-features --lib`, but does not run
  `cargo test --no-default-features --features equations`.
- CI does not run the minimal clippy target, docs build, or a size budget.
- CI runs only the default/full feature set for tests.

### 4. Default features are still “full renderer”

`default = ["stix", "full-typst", "svg-backend"]` gives the 23–31 MiB build.
The equation-only 11.5 MiB build requires explicit opt-in. For an
equation-only crate, that should be reversed.

### 5. Quality parity is verified only on one demo equation

The frame and SVG backends match exactly on the demo and the corpus renders
finite geometry, but there is no automated corpus-wide parity check between the
two backends.

### 6. Licensing/attribution and branch hygiene

- Vendored crates have `LICENSE-APACHE`, and `vendor/README.md` documents the
  changes, but there is no explicit `NOTICE` for the Typst modifications.
- The merged `size-reduction` branch still exists locally and remotely.

## Recommended next milestone: 0.2.0 “equation-first and reproducible”

Acceptance criteria:

1. Default build is the equation-only frame backend (11.5 MiB class).
2. Typst fork is exact-pinned and reproducible (`Cargo.lock` committed,
   `--locked` CI).
3. CI tests **both** the default/equations build and the full feature set, plus
   docs and a size budget.
4. Frame/SVG parity is tested across the whole corpus.
5. Vendored Typst attribution is explicit.
6. Publication strategy is decided and accidental publishing is prevented.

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
  - fail above a small budget, e.g. **12 MiB**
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
- `svg` already requires `svg-backend`.
- `cargo test` runs the equation path; `cargo test --all-features` checks the
  full path.
- Bump to `0.2.0` and update README/size table/changelog.
- Document that the full build is a parity/debug option, not the product.

### E. Distribution decision — P0/P1 (decision + 1–2 days)

Options:

1. **Git/workspace distribution only.**
   - Minimal fork stays in-repo; users depend on a git revision.
   - Optionally publish an upstream-compatible full build separately.
   - Lowest effort; no crates.io minimal build.

2. **Upstream the feature gates.**
   - Open Typst PRs for `typst-library` (plugins/loaders/bibliography/images),
     `typst-layout` rules and `typst-realize` HTML/bibliography.
   - If accepted, delete the fork and publish normally.
   - Best long-term, uncertain timeline.

3. **Publish renamed fork crates.**
   - e.g. `typst-equations-library`, `typst-equations-layout`, etc.
   - Rewrite dependency/lib names and maintain multiple published derivatives.
   - Publishable but heavy maintenance and confusing for users.

Recommendation:

- Treat the minimal build as **git-distributed** for now.
- Pursue upstream feature flags in parallel.
- Only publish the full upstream-compatible variant to crates.io if a crates.io
  presence is required; do not publish a broken/full-size package under the
  minimal name.
- Keep `publish = false` until one of these is chosen.

### F. Optional sub-10 MiB stretch — P2

Only if size is a hard requirement and quality stays intact:

- Gate raw syntax highlighting (`syntect`/`two-face`) with an unhighlighted raw
  fallback (~0.4 MiB).
- Gate regex/string extras behind a feature (~0.7 MiB); keep basic `text()`.
- Gate color management (`moxcms`) if RGB-only math colors are sufficient
  (~0.1 MiB).
- ICU line-breaking/hyphenation data is the remaining large item; high risk for
  non-Latin `text(...)` and multi-line content.

Gate each change with corpus/parity/screenshot checks and a size measurement.

### G. Optional wasm experiment — P3

- Build the `equations`/frame path for `wasm32-unknown-unknown`.
- Measure wasm size, compile time and memory.
- Document results; do not block native releases.

## Risks

| Risk | Mitigation |
| --- | --- |
| Typst API/version drift breaks the fork | Exact pins + committed lock; one documented rebase process per Typst release |
| Publishing blocks the project | Decide distribution before calling it released on crates.io |
| Default feature switch surprises users | 0.x experimental; document in README/CHANGELOG |
| Quality regression while chasing size | Corpus + frame/SVG parity + screenshot gate |
| Vendored code licensing | Apache-2.0 LICENSE + explicit NOTICE + vendor README |
| CI time grows | Keep the size job Linux-only; use rust-cache |

## Decisions needed

1. **Default build:** switch to `equations` for 0.2.0?
   Recommendation: yes.
2. **Distribution:** git-only minimal + upstream attempt, or publish renamed
   forks?
   Recommendation: git-only now, upstream in parallel, revisit publishing later.
3. **Size stretch:** stop at 11.5 MiB, or pursue <10 MiB?
   Recommendation: stop until release hygiene/parity are done; then decide.
4. **Wasm:** now or after 0.2.0?
   Recommendation: after 0.2.0.

## Immediate next actions

Done:

1. Commit `Cargo.lock`, exact-pin dependencies, add `vendor/NOTICE.md`.
2. Add the `equations` test/clippy/docs/size CI steps with `--locked`.
3. Delete the merged branch.

Remaining:

1. Decide distribution.
2. Revisit the optional sub-10 MiB stretch and wasm.
