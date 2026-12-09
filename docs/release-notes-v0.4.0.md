# typst-equations-egui 0.4.0

The equation renderer now has a lean backend that lays out one frame directly,
without going through a full Typst document/page compilation. The default
`release-size` CLI is **5.60 MiB** with embedded chemformula (5.54 MiB
without it), down from 9.8 MiB before this line of work.

## Highlights

- **Lean renderer backend:** the default build uses the new `crates/typst-lean-*`
  crate tree. It evaluates the equation source and lays out a single frame
  directly, with no `PagedDocument`, page, document or grid layout.
- **Vendor/lean parity:** a corpus-wide parity test compares size, baseline,
  vertex counts and index counts between the vendor and lean frame paths.
- **Chemformula enabled by default:** the `chemformula` feature embeds
  `@preview/chemformula:0.1.3` as a source prelude. `ch(...)` works directly in
  equations without package loading, network access or an explicit import. Its
  regex parser was replaced with a native Rust scanner, so the regex engine is
  not required.
- **Smaller assets and dependencies:** the bundled STIX font is stored
  zlib-compressed. The lean line breaker uses spaces/newlines/hyphens instead of
  ICU, and `glidesort`/ICC assets are full-build-only.
- **Extreme size mode:** `scripts/size-extreme.sh` uses nightly `build-std`,
  immediate-abort panics, static relocation and ICF to reach **4.5 MiB**, or
  **~4.0 MiB** with `STRIP_EH_FRAME=1`.
- **Full backend preserved:** `features = ["full"]` still uses the vendor Typst
  stack plus the optional SVG backend for parity and debugging.

## Size

| build | size |
| --- | ---: |
| default (chemformula) | **5,872,056 B (5.60 MiB)** |
| `--features equations` only | **5,812,944 B (5.54 MiB)** |
| extreme build | **4,751,656 B (4.5 MiB)** |
| extreme + `STRIP_EH_FRAME=1` | **4,157,576 B (4.0 MiB)** |

## Usage

```rust
use typst_equations_egui::{RenderOptions, TypstRenderer};

let mut renderer = TypstRenderer::with_stix()?;
renderer.paint(ui, "rho = m_i / V_gamma", &RenderOptions::default())?;
```

Chemformula is available by default:

```rust
renderer.paint(ui, r#"ch("CO2 + C -> 2 CO")"#, &RenderOptions::default())?;
```

Disable it with:

```sh
cargo build --no-default-features --features equations
```

Extreme size build:

```sh
rustup toolchain install nightly --component rust-src
scripts/size-extreme.sh
STRIP_EH_FRAME=1 scripts/size-extreme.sh
```

## Notes

- Chemformula is enabled by default; the equations-only lean build omits it.
- The lean build intentionally omits regex helpers, preset color maps, package
  manifests, datetime formatting, ICU line breaking, parallel layout, text
  decoration rules and most non-math global functions. Use `full` when those are
  needed.
- `panic = "immediate-abort"` and `.eh_frame` stripping are opt-in CLI build
  choices; normal release builds keep the panic boundary.
- The public API remains experimental and may change with Typst releases.
- crates.io publishing remains intentionally disabled; releases are distributed
  from this Git repository.
