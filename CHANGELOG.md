# Changelog

## 0.2.0 — unreleased

- Equation-only build is now the default (`equations`); `full` opts into the
  upstream Typst stack and SVG backend.
- Direct Typst-frame backend; the SVG backend is optional behind `full` /
  `svg-backend`.
- Vendored, feature-gated Typst 0.15.1 crates with exact pins and a committed
  lockfile.
- `0.01pt` curve flattening, MSAA-enabled examples, and corpus-wide frame/SVG
  parity checks.
- Minimal renderer-only size: **~11.5 MiB** with `release-size` + default
  features.
- CI covers full and equations builds, docs with warnings denied, and a 12 MiB
  size budget.
- crates.io publishing is disabled until the vendored-fork distribution
  strategy is decided.
- Initial experimental equation renderer scaffold (0.1.0).
