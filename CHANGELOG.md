# Changelog

## 0.1.0 — unreleased

- Initial experimental release as `typst-equations-egui`.
- Typst equation source → Typst layout → SVG → vector egui meshes.
- Display and inline math with measured size and baseline.
- Caller-supplied fonts plus an optional bundled STIX Two Math face.
- Color-independent compiled-scene cache with entry and memory bounds.
- Fit-to-width geometry scaling without recompilation.
- Tighter `0.01pt` curve flattening and MSAA-enabled examples for smooth
  vector edges.
- Single `usvg` version shared with Typst, removing a duplicate SVG stack.
- Direct Typst-frame backend for equation-only builds; no SVG serialization or
  parsing. The SVG backend is optional behind `svg-backend`.
- `equations` feature set with vendored, feature-gated Typst crates.
- Minimal renderer-only size: **~11.5 MiB** with `release-size` + `equations`.
- Opt-in `release-size` profile (`opt-level = "z"`, `panic = "abort"`).
- Explicit errors for unsupported SVG features, oversized input and panics.
- Examples for display math, inline math and SVG output.
