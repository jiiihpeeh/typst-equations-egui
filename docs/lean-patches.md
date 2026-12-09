# Lean crate patches

These crates are copies of the vendored Typst 0.15.1 fork under `vendor/`.
`vendor/` remains the reference implementation and powers the `full` build.
Intentional lean-only differences are recorded here.

## Phase 0 — scaffolding

- Copied:
  - `vendor/typst` → `crates/typst-lean`
  - `vendor/typst-library` → `crates/typst-lean-library`
  - `vendor/typst-layout` → `crates/typst-lean-layout`
  - `vendor/typst-realize` → `crates/typst-lean-realize`
  - `vendor/typst-eval` → `crates/typst-lean-eval`
- Renamed package and library names so lean and vendor crates can coexist:
  - `typst-lean`, `typst_lean`
  - `typst-lean-library`, `typst_lean_library`
  - `typst-lean-layout`, `typst_lean_layout`
  - `typst-lean-realize`, `typst_lean_realize`
  - `typst-lean-eval`, `typst_lean_eval`
- Internal path dependencies now point at the lean copies. Dependency keys keep
  the original `typst-library` / `typst-layout` names so existing imports and
  `::typst_library` macro paths continue to resolve.
- Removed the HTML dependency, features and wiring from the lean facade and lean
  realize crates; the copied HTML branches are replaced with no-op lean variants.
- Set `publish = false` on every lean crate.
- Mirrored the optional chemformula feature flags, the native regex-free parser
  module and the corresponding layout, visualize and rule registrations into
  the lean copies.
- The lean tree is selected by the root crate for non-`full` builds. `full`
  continues to use the vendor crates.
- Added and use `typst_lean::compile_frame` for direct frame layout. The page
  baseline is preserved as `frame.height()`, matching the previous auto-page
  baseline. Vendor/lean frame parity passes across the corpus.
- The lean rule map registers only equation and raw-text rules.
- The lean layout uses a simple space/newline/hyphen line breaker by default.
  ICU segmentation, Unicode line-break properties, CJK data and hyphenation are
  behind the `complex-linebreak` feature (enabled by `full`).
- The bundled STIX font is stored zlib-compressed in `typst-equations-egui`.
- `glidesort` and ICC assets are optional/full-build-only; the lean build uses
  the standard library sort and a naive CMYK fallback.
