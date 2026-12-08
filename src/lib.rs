//! Experimental Typst math rendering for egui.
//!
//! Typst lays out the math, emits SVG, and this crate tessellates that SVG into
//! egui meshes. The result is vector geometry, not a rasterized texture.
//!
//! ```no_run
//! use typst_egui::{RenderOptions, TypstRenderer};
//!
//! # fn demo(ui: &mut egui::Ui) -> Result<(), typst_egui::Error> {
//! let mut renderer = TypstRenderer::with_stix()?;
//! let options = RenderOptions::default();
//! renderer.paint(ui, "delta rho = sqrt((delta m)^2 + (delta V)^2)", &options)?;
//! # Ok(())
//! # }
//! ```
//!
//! Status: 0.1, experimental. The public API is small and will evolve with
//! Typst's own releases.

mod engine;
mod error;
mod renderer;
mod svg;
mod world;

pub use error::Error;
pub use renderer::{RenderOptions, RenderedMath, TypstRenderer};
