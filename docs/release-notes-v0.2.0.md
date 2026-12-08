# typst-equations-egui 0.2.0

Equation-only Typst rendering for egui, now distributed from Git.

## Highlights

- **Equation-first defaults.** `default = ["equations"]`; the minimal build uses
  the direct Typst-frame backend and bundles STIX.
- **11.5 MiB renderer-only CLI** with `release-size` + default features.
- **Full parity/debug path.** `features = ["full"]` restores upstream Typst and
  the SVG backend.
- **Vendored Typst 0.15.1** with feature-gated document-only stacks.
- **Exact pins + committed lockfile**, `publish = false` until distribution is
  revisited.
- **Quality checks:** 0.01pt curve flattening, 4× MSAA examples, corpus-wide
  frame/SVG parity, docs and a 12 MiB size budget in CI.

## Install from Git

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.2.0" }
```

For the full/SVG path:

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.2.0", features = ["full"] }
```

## Notes

- Typical equation sizes, metrics and the demo screenshot are in the README.
- crates.io publishing is intentionally disabled until the Typst feature gates
  are upstreamed or the fork is published under separate names.
