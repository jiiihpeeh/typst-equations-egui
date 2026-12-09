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
//! [`TypstRenderer::render_svg`] and [`TypstRenderer::render_png`] export the
//! same equation as a standalone SVG document or a raster PNG, without
//! enabling any extra features.
//!
//! Typst compiles in a detached world: there is no filesystem, network,
//! package or system-font access. Equation source length, bracket nesting,
//! tessellated vertex count and the compiled-scene cache are all bounded.
//!
//! Curves are flattened at `0.01pt`, but egui does not feather raw triangle
//! meshes. Enable MSAA in the rendering backend for smooth glyph edges; with
//! eframe, use `NativeOptions { multisampling: 4, .. }`.
//!
//! Status: 0.1, experimental. The public API is small and will evolve with
//! Typst's own releases.

#[cfg(feature = "chemformula")]
mod chemformula;
#[cfg(feature = "full")]
mod engine;
#[cfg(any(not(feature = "full"), test))]
#[cfg_attr(feature = "full", allow(dead_code))]
mod engine_lean;
mod error;
#[cfg(all(
    feature = "full",
    any(not(feature = "svg-backend"), feature = "frame-backend")
))]
mod frame;
#[cfg(any(not(feature = "full"), test))]
#[cfg_attr(feature = "full", allow(dead_code))]
mod frame_lean;
#[cfg(all(
    test,
    feature = "full",
    feature = "equations",
    feature = "stix",
    feature = "frame-backend"
))]
mod parity;
mod png;
mod renderer;
mod svg;
#[cfg(feature = "full")]
mod world;
#[cfg(any(not(feature = "full"), test))]
#[cfg_attr(feature = "full", allow(dead_code))]
mod world_lean;

// Re-export the egui version this crate was built against so consumers can
// avoid a second, incompatible egui in their dependency tree.
pub use egui;

pub use error::Error;
pub use png::{PngImage, PngOptions};
pub use renderer::{RenderOptions, RenderedMath, TypstRenderer};
