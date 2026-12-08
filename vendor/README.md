# Vendored Typst crates

These crates are minimal forks of Typst 0.15.1, used to shrink the
equation-only renderer. They are Apache-2.0 licensed; see `LICENSE-APACHE` in
each crate.

## typst-library

- Upstream: `typst-library` 0.15.1 from crates.io
  (<https://github.com/typst/typst>).
- Purpose: make optional document features removable at compile time.

Changes:

- Added features: `full`, `plugin`, `loading`, `lorem`.
- Made `wasmi`, `ciborium`, `csv`, `serde_json`, `toml` and `lipsum` optional.
- Gated the `plugin` module, function variant and registration.
- Gated the JSON/YAML/TOML/CSV/CBOR/XML/read loading modules and registrations.
- Gated the `lorem` module and registration.
- Kept the core `DataSource`/`Load` traits so bibliography, raw text and image
  types still compile.

The `full` feature restores upstream behavior and is enabled by
`typst-equations-egui`'s default `full-typst` feature.

## Maintenance

Keep the patches small and feature-gated. When updating Typst, reapply the same
feature gates against the new upstream sources and run the full/minimal feature
matrix. The long-term goal is to upstream the feature gates and delete this
directory.
