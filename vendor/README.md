# Vendored Typst crates

These crates are minimal forks of Typst 0.15.1, used to shrink the
equation-only renderer. They are Apache-2.0 licensed; see `LICENSE-APACHE` in
each crate.

## typst-library

- Upstream: `typst-library` 0.15.1 from crates.io
  (<https://github.com/typst/typst>).
- Purpose: make optional document features removable at compile time.

Changes:

- Added features: `full`, `plugin`, `loading`, `lorem`, `bibliography`,
  `images`, `raw-highlighting`, `color-management`, `color-maps`, `regex`,
  `parallel`, `datetime`, `minimal`, `chemformula`.
- Made `wasmi`, `ciborium`, `csv`, `serde_json`, `toml`, `lipsum`, `syntect`,
  `two-face` and `moxcms` optional.
- Gated the `plugin` module, function variant and registration.
- Gated the JSON/YAML/TOML/CSV/CBOR/XML/read loading modules and registrations.
- Gated the `lorem` module and registration.
- Gated the `CiteElem`/`BibliographyElem` and `ImageElem` registrations.
- Gated bibliography calls in `RefElem`, quote attributions and cite grouping so
  the hayagriva/citationberg code is unreachable in minimal builds. The element
  types remain compiled for source compatibility; linker GC removes their heavy
  dependencies.
- Kept the core `DataSource`/`Load` traits and element types so quote, reference
  and figure code still compile.
- Gated raw syntax highlighting (`raw-highlighting`): the `syntect`/`two-face`
  path is compiled out and raw text is emitted unhighlighted.
- Gated ICC color management (`color-management`): CMYK→sRGB uses a naive
  fallback when disabled.
- Gated preset color maps (`color-maps`): the `color.map` module is empty when
  disabled.
- Gated the regex engine (`regex`): regex selectors and string regex helpers
  are unavailable, and regex/text show rules are inert when disabled. The
  `Regex` type remains for source compatibility, but `regex()` returns an
  error.
- Gated rayon-based parallel layout (`parallel`): `Engine::parallelize` runs
  serially instead.
- Gated datetime formatting and TOML datetime parsing (`datetime`): the
  `datetime.display()` function reports that formatting is disabled and the
  `time` format/parse code is dropped. The `loading` feature also gates TOML
  datetime parsing.
- Added `minimal`: registers only the equation-relevant elements in the global
  scope (foundations, text, page layout, colors and symbols) and omits the
  model, PDF, introspection, shape and text-decoration definitions.
- Added `chemformula`: re-enables the `box`, `stack`, `align` and `line`
  definitions used by the embedded chemformula package, and registers the
  native regex-free parser helpers in
  `src/foundations/chemformula.rs`.
- Made `regex`, `regex-syntax` and `rayon` optional; image/SVG dependencies are
  still compiled but linker-collected when unused.

The `full` feature restores upstream behavior and is enabled by
`typst-equations-egui`'s `full` feature (not the default).

## typst-layout

- Upstream: `typst-layout` 0.15.1.
- Added features: `full` (default off), `bibliography`, `images`,
  `minimal-rules`, `chemformula`.
- Added `minimal-rules`, which registers only the equation rule plus the text
  decoration and raw rules used by the equation renderer. With `chemformula`,
  it also registers the alignment, stack and line rules.
- Gated the bibliography/citation show rules and the image layout module.
- This makes bibliography and image decoder code unreachable in minimal builds
  while keeping the upstream rules in full builds.

## typst-realize

- Upstream: `typst-realize` 0.15.1.
- Added features: `full` (default off), `html`, `bibliography`.
- Gated the HTML-specific checks and cite grouping.
- Made `typst-html` optional.

## typst

- Upstream: `typst` 0.15.1.
- Added features: `full` (default off) and `html`.
- `full` enables upstream features on the vendored library/layout/realize
  crates; HTML is gated behind `html`.
- When HTML is off, the routine table uses an empty `html` module, no MathML
  body and an identity span-fill function.

## typst-eval, typst-html, typst-svg

- Upstream: 0.15.1.
- Vendored primarily so they resolve the same path `typst-library` types as the
  other forked crates.
- `typst-eval` gains a `packages` feature (enabled by `full`): `toml` is
  optional and package imports report an error when disabled.
- `typst-realize` no longer depends on the `regex` crate directly; it uses the
  `RegexMatch` type exposed by `typst-library`.
- The other changes are path dependencies and exact version pins for the
  registry Typst crates.

## Distribution

All vendored Typst crates are wired with **direct path dependencies** from the
root package and from each other. `[patch.crates-io]` is not used because Cargo
ignores patches in dependency manifests; path dependencies are what make a
downstream Git dependency use the minimal fork. The root package has
`publish = false`.

## Maintenance

Keep the patches small and feature-gated. When updating Typst, reapply the same
feature gates against the new upstream sources and run the full/minimal feature
matrix. The long-term goal is to upstream the feature gates and delete this
directory.
