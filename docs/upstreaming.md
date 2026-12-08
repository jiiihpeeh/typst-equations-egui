# Upstreaming the Typst feature gates

The long-term distribution option is to upstream the feature gates so the
equation-only build can use the crates.io Typst releases. This document records
the scoped changes and a suggested upstream series.

## Baseline

- Upstream version: **Typst 0.15.1**
- Vendored crates: `typst`, `typst-library`, `typst-layout`, `typst-realize`,
  `typst-eval`, `typst-html`, `typst-svg`
- The default upstream build must remain unchanged. All new features should be
  opt-in (`minimal`/`equations`), with full behavior as the default.

## Guiding principle

Keep the public types and functions intact. Gate **registrations, decoders,
loaders, plugins and show rules** so linker GC can remove the implementation and
its heavy dependencies. Do not remove element types that other layout/model code
references.

## Proposed feature groups

### `typst-library`

- `plugin`: `wasmi` and `foundations/plugin.rs`; gate `FuncInner::Plugin` and its
  match arms, `plugin()` registration.
- `loading`: JSON/YAML/TOML/CSV/CBOR/XML/read modules and their registrations.
  Keep `DataSource`/`Load`/`Loaded`.
- `lorem`: `lipsum` and the `lorem()` function.
- `bibliography`: bibliography/citation parsing and formatting. In a minimal
  proposal, gate the `CiteElem`/`BibliographyElem` registrations and the
  bibliography-aware branches in `RefElem`, quote attribution and cite grouping.
  Keeping the modules compiled but unreachable is enough for linker GC; optional
  dependencies can be gated later.
- `images`: image decoder modules/registration. Keep image type definitions if
  layout/figure code still references them.
- `raw-highlighting`: gate `syntect`/`two-face` and provide an unhighlighted raw
  fallback.

### `typst-layout`

- `bibliography`: gate `CITE_GROUP_RULE`, `BIBLIOGRAPHY_RULE`,
  `CSL_LIGHT_RULE`, `CSL_INDENT_RULE` and quote label-citation handling.
- `images`: gate `IMAGE_RULE` and the `image` layout module.

### `typst-realize`

- `html`: gate the three `typst-html` checks and make the dependency optional.
- `bibliography`: gate the `CITES` grouping rule, its arrays, imports and
  `finish_cites`.

### `typst`

- `html`: enable `typst-html` and `typst-realize/html`.
- `full` (or rely on defaults): enable upstream features on the vendored
  library/layout/realize crates.
- Provide empty/stub routine-table entries when HTML is disabled.

## Suggested PR series

1. `typst-library`: add optional dependency/features for plugin, loaders and
   lorem. Default unchanged.
2. `typst-library`: gate bibliography and image registration/reachability with
   `bibliography`/`images` features. Default unchanged.
3. `typst-layout`: add `bibliography`/`images` gates around show rules and the
   image layout module.
4. `typst-realize`: add `html` and `bibliography` gates.
5. `typst`: add matching `html`/`full` features and routine-table stubs.
6. Optional: raw highlighting, ICC color management and ICU/text trimming.

Each PR should keep full builds behavior-identical and include a feature-matrix
CI job.

## Reproducing the diffs

Use `scripts/upstream-diff.sh` to write source diffs against the registry
sources. The diffs intentionally include `Cargo.toml`, but the vendored manifests
also contain **local path dependencies and exact pins** that should not be
upstreamed; keep only the feature/optional-dependency changes.

```sh
scripts/upstream-diff.sh
ls target/upstream-patches
```

## Why this matters

If the gates land upstream, the crate can drop the fork, remove the local path
dependencies, and publish a normal crates.io release with an `equations` feature.
Until then, the repository is consumed as a Git dependency with vendored path
dependencies.
