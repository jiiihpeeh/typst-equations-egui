# Third-party notices

This repository contains modified source code from **Typst 0.15.1**.

- Upstream: <https://github.com/typst/typst>
- Vendored crates: `typst`, `typst-library`, `typst-layout`, `typst-realize`
- License: Apache-2.0. The license text is included as `LICENSE-APACHE` in
  each vendored crate directory and in the repository root.

Modifications are limited to feature-gating document-only functionality so the
equation renderer can omit it from minimal builds. The exact changes are
documented in [`README.md`](README.md) in this directory.

Typst is a project of the Typst GmbH and the Typst Project Developers. This
repository is not affiliated with or endorsed by the Typst project.
