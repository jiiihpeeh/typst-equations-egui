# typst-equations-egui 0.4.1

Patch release for the fontless build.

## Fix

- `cargo build --no-default-features` / `cargo check --no-default-features --lib`
  now compiles. The lean backend and its dependencies are always available, so
  the library no longer requires the `equations` feature just to resolve its
  backend modules.
- Default builds, geometry, feature behavior and the extreme size mode are
  unchanged.

## Install from Git

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.4.1" }
```
