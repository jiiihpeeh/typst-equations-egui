use typst_egui::{RenderOptions, TypstRenderer};

#[test]
fn renders_simple_math() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions {
        size_pt: 24.0,
        ..Default::default()
    };
    let rendered = renderer
        .render("rho = m_i / V_gamma", &options)
        .expect("render");
    assert!(!rendered.shapes.is_empty());
    assert!(rendered.size.x > 0.0 && rendered.size.y > 0.0);
}

#[test]
fn renders_the_error_propagation_example() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let rendered = renderer
        .render(
            "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)",
            &RenderOptions::default(),
        )
        .expect("render");
    assert!(rendered.size.x > 100.0);
    assert!(rendered.size.y > 20.0);
}

#[test]
fn svg_escape_hatch_works() {
    let renderer = TypstRenderer::with_stix().expect("STIX");
    let svg = renderer
        .render_svg("a^2 + b^2 = c^2", 20.0, true)
        .expect("svg");
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));
}
