# typst-equations-egui 0.4.2

Patch release for Windows/CRLF checkouts.

## Fix

- The embedded chemformula prelude now strips its internal parser import for
  both LF and CRLF source checkouts. This fixes Windows builds where Git checked
  the bundled Typst source out with CRLF line endings.
- Adds a regression test for the import stripping.
- No API, geometry or size changes.

## Install from Git

```toml
[dependencies]
typst-equations-egui = { git = "https://github.com/jiiihpeeh/typst-equations-egui", tag = "v0.4.2" }
```
