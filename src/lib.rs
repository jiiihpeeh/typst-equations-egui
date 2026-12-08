//! Experimental Typst equation rendering for egui.
//!
//! Typst lays out the equation, emits SVG, and this crate tessellates that SVG
//! into egui meshes. The result is vector geometry, not a rasterized texture.
//!
//! ```no_run
//! use typst_equations_egui::{RenderOptions, TypstRenderer};
//!
//! # fn demo(ui: &mut egui::Ui) -> Result<(), typst_equations_egui::Error> {
//! let mut renderer = TypstRenderer::with_stix()?;
//! let options = RenderOptions::default();
//! renderer.paint(ui, "delta rho = sqrt((delta m)^2 + (delta V)^2)", &options)?;
//! # Ok(())
//! # }
//! ```
//!
//! The core entry point is [`TypstRenderer::render`], which returns
//! [`RenderedMath`] with vector `shapes`, a measured `size` and a `baseline`
//! for inline alignment. [`TypstRenderer::paint`] is a convenience for the
//! common display-math case.
//!
//! Typst compiles in a detached world: there is no filesystem, network,
//! package or system-font access. Equation source length, bracket nesting,
//! tessellated vertex count and the compiled-scene cache are all bounded.
//!
//! Status: 0.1, experimental. The public API is small and will evolve with
//! Typst's own releases.

mod engine;
mod error;
mod renderer;
mod svg;
mod world;

// Re-export the egui version this crate was built against so consumers can
// avoid a second, incompatible egui in their dependency tree.
pub use egui;

pub use error::Error;
pub use renderer::{RenderOptions, RenderedMath, TypstRenderer};
