use typst_equations_egui::{RenderOptions, TypstRenderer};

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
    assert!(rendered.baseline > 0.0 && rendered.baseline < rendered.size.y);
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

#[cfg(feature = "svg-backend")]
#[test]
fn svg_escape_hatch_works() {
    let renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions {
        size_pt: 20.0,
        ..Default::default()
    };
    let svg = renderer
        .render_svg("a^2 + b^2 = c^2", &options)
        .expect("svg");
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));
}

#[test]
fn custom_fonts_are_accepted() {
    let renderer =
        TypstRenderer::new([include_bytes!("../assets/STIXTwoMath-Regular.otf").as_slice()])
            .expect("font");
    assert_eq!(renderer.font_family(), "STIX Two Math");
    assert_eq!(
        renderer.font_families().collect::<Vec<_>>(),
        vec!["STIX Two Math"]
    );
}

#[test]
fn duplicate_fonts_are_deduplicated_in_the_fallback_list() {
    let stix = include_bytes!("../assets/STIXTwoMath-Regular.otf").as_slice();
    let renderer = TypstRenderer::new([stix, stix]).expect("fonts");
    assert_eq!(
        renderer.font_families().collect::<Vec<_>>(),
        vec!["STIX Two Math"]
    );
}

#[test]
fn empty_font_list_is_rejected() {
    let result = TypstRenderer::new(Vec::<&[u8]>::new());
    assert!(matches!(result, Err(typst_equations_egui::Error::Font(_))));
}
