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
  `images`.
- Made `wasmi`, `ciborium`, `csv`, `serde_json`, `toml` and `lipsum` optional.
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

The `full` feature restores upstream behavior and is enabled by
`typst-equations-egui`'s default `full-typst` feature.

## typst-layout

- Upstream: `typst-layout` 0.15.1.
- Added features: `full` (default off), `bibliography`, `images`.
- Gated the bibliography/citation show rules and the image layout module.
- This makes bibliography and image decoder code unreachable in minimal builds
  while keeping the upstream rules in full builds.

## typst-realize

- Upstream: `typst-realize` 0.15.1.
- Added features: `html` (default off).
- Gated the three HTML-specific checks and made `typst-html` optional.

## typst

- Upstream: `typst` 0.15.1.
- Added feature: `html` (default off), which enables `typst-html` and
  `typst-realize/html`.
- When HTML is off, the routine table uses an empty `html` module, no MathML
  body and an identity span-fill function.

## Maintenance

Keep the patches small and feature-gated. When updating Typst, reapply the same
feature gates against the new upstream sources and run the full/minimal feature
matrix. The long-term goal is to upstream the feature gates and delete this
directory.
