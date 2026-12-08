//! Renderer-only smoke/measurement CLI (no SVG dependency).
//!
//! Run with:
//!   cargo run --example measure
//!   cargo run --no-default-features --features stix --example measure

use typst_equations_egui::{RenderOptions, TypstRenderer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let math = std::env::args().nth(1).unwrap_or_else(|| {
        "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)".to_string()
    });

    let mut renderer = TypstRenderer::with_stix()?;
    let rendered = renderer.render(&math, &RenderOptions::default())?;

    let vertices = rendered
        .shapes
        .iter()
        .map(|shape| match shape {
            typst_equations_egui::egui::Shape::Mesh(mesh) => mesh.vertices.len(),
            _ => 0,
        })
        .sum::<usize>();

    println!(
        "{:.1}x{:.1} pt, baseline {:.1} pt, {} vertices",
        rendered.size.x, rendered.size.y, rendered.baseline, vertices
    );
    Ok(())
}
