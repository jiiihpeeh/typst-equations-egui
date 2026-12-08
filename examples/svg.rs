//! Print the intermediate SVG for a Typst equation.
//!
//! Run with `cargo run --example svg -- "a^2 + b^2 = c^2"`.

use typst_equations_egui::{RenderOptions, TypstRenderer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let math = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "rho = m_i / V_gamma".to_string());
    let renderer = TypstRenderer::with_stix()?;
    let options = RenderOptions {
        size_pt: 24.0,
        display: true,
        ..Default::default()
    };
    println!("{}", renderer.render_svg(&math, &options)?);
    Ok(())
}
