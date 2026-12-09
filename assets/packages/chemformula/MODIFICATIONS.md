# Modifications to chemformula 0.1.3

This is a modified copy of the upstream
[`chemformula`](https://typst.app/universe/package/chemformula) package
(version 0.1.3, MIT licensed).

Changes:

- Replaced the regular-expression based parser in `src/parser.typ` with a
  regex-free parser implemented in Rust
  (`vendor/typst-library/src/foundations/chemformula.rs`, mirrored in
  `crates/typst-lean-library/`).
- `src/parser.typ` now only provides thin Typst wrappers around native
  functions such as `chem-parse-reaction` and `chem-trim-chars`.
- Replaced the remaining regex-based string operations in
  `src/chemformula.typ` with native character/string helpers.
- The package therefore no longer requires the Typst regex engine.

The package can still be used through its normal `ch` function. The embedding
in `typst-equations-egui` concatenates `src/parser.typ` and
`src/chemformula.typ` into a source prelude, so no package import is needed.
