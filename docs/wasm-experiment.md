# Wasm experiment

Status: experiment completed after the `v0.2.0` release. The default
equation-only build **compiles and runs** for `wasm32-unknown-unknown` through a
`wasm-bindgen` wrapper. Wasm support is not wired into the crate, CI or release
artifacts yet; this document records the measured baseline.

## What was tested

A throwaway `cdylib` wrapper (not part of this repository) depended on the
released tag:

```toml
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.2.0" }
wasm-bindgen = "0.2"
```

It exported one function:

```rust
#[wasm_bindgen]
pub fn render(math: &str) -> Result<String, JsValue> {
    let mut renderer = TypstRenderer::with_stix()?;
    let rendered = renderer.render(math, &RenderOptions::default())?;
    // -> "width,height,baseline,vertices"
}
```

The release profile used `opt-level = "z"`, fat LTO, `codegen-units = 1` and
`panic = "abort"`. The wrapper was built with `wasm-pack --target nodejs` and
then optimized manually (see gotchas below). All runtime checks were executed in
Node.js 22.14.0 on x86_64 Linux.

## Results

| artifact | size |
| --- | ---: |
| `measure` example, raw `.wasm` (unoptimized, names included) | 15.86 MB (15.12 MiB) |
| `measure` example, `wasm-opt -Oz` + strip | 13.04 MB (12.43 MiB) |
| `wasm-bindgen` wrapper, raw `.wasm` | 9.65 MB (9.20 MiB) |
| `wasm-bindgen` wrapper, `wasm-opt -Oz` + strip | **9.20 MB (8.77 MiB)** |

For comparison, the native renderer-only CLI at the `v0.2.0` tag used for this
harness is ~11.5 MiB with the same features (it is ~9.8 MiB on current `main`
after the post-release size cuts, which this wasm build predates). The wasm
module is smaller because the aborting panic strategy, LTO and `opt-level = "z"`
remove unwinding and other native-only code.

Compile time for the cold `measure` example build (all dependencies, including
the unused eframe dev-dependencies that Cargo builds for examples) was about
**4m41s** on the reference machine. Rebuilding the wrapper after dependencies
were cached took under a second.

### Runtime

Four representative equations, rendered in order in one Node process:

| equation | first-run wall time | metrics (same as native) |
| --- | ---: | --- |
| `a^2 + b^2 = c^2` | ~50–80 ms | `124.9×24.9 pt`, baseline `22.9 pt`, 640 vertices |
| `delta rho = sqrt(...)` | ~11–15 ms | `238.9×76.0 pt`, baseline `74.0 pt`, 2176 vertices |
| Gaussian integral | ~8–9 ms | `190.8×69.1 pt`, baseline `67.1 pt`, 1405 vertices |
| `sum_(i=1)^n i = (n(n+1))/2` | ~8 ms | `158.8×67.9 pt`, baseline `65.9 pt`, 989 vertices |

Timings include constructing a fresh `TypstRenderer` and the first (cold) Typst
compile per call; there is no shared renderer in the wrapper. The first call is
dominated by startup/JIT warm-up.

Wasm linear memory:

- after module init: **5.9 MiB**
- after the first renders: **8.1 MiB**
- stable across further renders (bounded scene cache; no unbounded growth was
  observed over four equations)

The Node process RSS was ~67 MiB before loading and ~86–87 MiB after renders,
including the JS runtime and the module itself.

## Gotchas

1. **`wasm-opt` feature flags.** wasm-pack runs `wasm-opt -O` without the
   proposal flags, and the Typst build uses bulk memory and nontrapping float
   conversions. The default invocation fails validation. Disable wasm-pack's
   optimization and run it manually:

   ```toml
   [package.metadata.wasm-pack.profile.release]
   wasm-opt = false
   ```

   ```sh
   wasm-opt -Oz \
     --enable-bulk-memory \
     --enable-nontrapping-float-to-int \
     --enable-sign-ext \
     --enable-mutable-globals \
     --enable-reference-types \
     --enable-multivalue \
     typst_equations_egui_wasm_bg.wasm -o optimized.wasm
   ```

   Do not use `--all-features`: it emitted output that Node rejected with
   `unknown import kind 0x7f`.

2. **`strip = "symbols"` warning.** wasm-pack warns that the `target_features`
   section is missing when `strip` is enabled, so it cannot detect enabled
   proposals. This is harmless if optimization is done manually as above, but
   keep the un-stripped `wasm-bindgen` output as the `wasm-opt` input.

3. **No WASI.** The module targets `wasm32-unknown-unknown` and needs the
   `wasm-bindgen` JS glue; it is not a standalone WASI command. The `measure`
   example binary compiles but has no usable stdout and is not a runtime
   harness.

4. **Synchronous compilation.** `render` blocks the JS thread while Typst
   compiles. A browser integration should call it from a worker or yield, and
   should reuse a renderer instance to benefit from the scene cache.

## Conclusion

Wasm is viable for the equation-only path without changing the renderer: the
same code renders identical geometry, at a size comparable to the native
minimal build. The main integration work is a proper JS/browser wrapper, a
worker-friendly API, and CI coverage — not the Typst/frame backend itself. This
does not block native releases.

## Reproduction sketch

```sh
# In the wrapper crate:
wasm-pack build --target nodejs --release
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int \
  --enable-sign-ext --enable-mutable-globals --enable-reference-types \
  --enable-multivalue pkg/<name>_bg.wasm -o pkg/<name>_bg.wasm
node run.js
```
