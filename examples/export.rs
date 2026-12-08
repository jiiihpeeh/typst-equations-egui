//! Export an equation as SVG and PNG files.
//!
//! Run with `cargo run --example export -- "a^2 + b^2 = c^2" [output-prefix]`.

use std::path::Path;

use typst_equations_egui::{PngOptions, RenderOptions, TypstRenderer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let math = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "rho = m_i / V_gamma".to_string());
    let prefix = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "equation".to_string());

    let renderer = TypstRenderer::with_stix()?;
    let options = RenderOptions {
        size_pt: 24.0,
        display: true,
        ..Default::default()
    };

    let svg_path = Path::new(&prefix).with_extension("svg");
    let png_path = Path::new(&prefix).with_extension("png");

    let svg = renderer.render_svg(&math, &options)?;
    std::fs::write(&svg_path, &svg)?;

    let png = renderer.render_png(
        &math,
        &options,
        &PngOptions {
            scale: 2.0,
            background: None,
        },
    )?;
    std::fs::write(&png_path, &png.data)?;

    println!(
        "wrote {} ({}) and {} ({}×{}, {})",
        svg_path.display(),
        format_bytes(svg.len()),
        png_path.display(),
        png.width,
        png.height,
        format_bytes(png.data.len()),
    );
    Ok(())
}

fn format_bytes(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}
