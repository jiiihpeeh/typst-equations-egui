# typst-equations-egui 0.2.1

The minimal equation renderer is now **below 10 MiB**, and the wasm feasibility
experiment is documented.

## Highlights

- **9.8 MiB renderer-only CLI** (10,253,368 bytes) with `release-size` +
  default features, down from 11.5 MiB in 0.2.0.
- Raw syntax highlighting (`syntect`/`two-face`) is now opt-in via
  `raw-highlighting`; the minimal build emits raw text unhighlighted.
- ICC color management (`moxcms`) is now opt-in via `color-management`; the
  minimal build uses a naive CMYK→sRGB fallback.
- `features = ["full"]` restores upstream behavior for both.
- New corpus cases cover raw text and CMYK colors.
- CI now enforces a **10 MiB** Linux size budget.
- **Wasm experiment documented:** the equation-only path builds and runs under
  `wasm32-unknown-unknown` through a `wasm-bindgen` wrapper (8.8 MiB optimized
  module, ~8 MiB linear memory, geometry identical to native). No browser or
  worker integration ships yet.

## Install from Git

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.2.1" }
```

For the full/SVG path:

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.2.1", features = ["full"] }
```

## Notes

- The default build is still equation-only; the full build remains a parity and
  debugging option.
- Raw blocks and CMYK colors in the minimal build now differ slightly from
  upstream Typst; see the README limitations section.
- crates.io publishing remains intentionally disabled.
