use typst_equations_egui::{Error, RenderOptions, TypstRenderer};

#[test]
fn size_scales_with_em_size() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let small = RenderOptions {
        size_pt: 12.0,
        display: false,
        ..Default::default()
    };
    let large = RenderOptions {
        size_pt: 24.0,
        display: false,
        ..Default::default()
    };

    let small = renderer.render("x^2 + y^2", &small).expect("small");
    let large = renderer.render("x^2 + y^2", &large).expect("large");

    assert!(large.size.x > small.size.x * 1.5);
    assert!(large.size.y > small.size.y * 1.5);
    assert!(large.baseline > small.baseline * 1.5);
}

#[test]
fn max_width_scales_uniformly_without_recompiling() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let math = "a + b + c + d + e + f + g + h";
    let base = renderer
        .render(math, &RenderOptions::default())
        .expect("base render");
    let target = base.size.x * 0.5;
    let narrow = RenderOptions {
        max_width: Some(target),
        ..Default::default()
    };
    let scaled = renderer.render(math, &narrow).expect("scaled render");

    let factor = target / base.size.x;
    assert!((scaled.size.x - target).abs() < 0.01);
    assert!((scaled.size.y - base.size.y * factor).abs() < 0.01);
    assert!((scaled.baseline - base.baseline * factor).abs() < 0.01);
    assert_eq!(renderer.cache_len(), 1);
}

#[test]
fn max_width_does_not_upscale_small_math() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let base = renderer
        .render("x", &RenderOptions::default())
        .expect("base");
    let options = RenderOptions {
        max_width: Some(base.size.x * 10.0),
        ..Default::default()
    };
    let rendered = renderer.render("x", &options).expect("render");
    assert!((rendered.size.x - base.size.x).abs() < 0.01);
}

#[cfg(not(feature = "svg-backend"))]
#[test]
fn frame_backend_matches_svg_reference_metrics() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let rendered = renderer
        .render(
            "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)",
            &RenderOptions::default(),
        )
        .expect("render");

    // Values produced by the SVG backend for the same input.
    assert!((rendered.size.x - 238.9).abs() < 0.2);
    assert!((rendered.size.y - 76.0).abs() < 0.2);
    assert!((rendered.baseline - 74.0).abs() < 0.2);

    let vertices = rendered
        .shapes
        .iter()
        .map(|shape| match shape {
            typst_equations_egui::egui::Shape::Mesh(mesh) => mesh.vertices.len(),
            _ => 0,
        })
        .sum::<usize>();
    assert_eq!(vertices, 2176);
}

#[test]
fn large_display_math_stays_sane() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions {
        size_pt: 96.0,
        ..Default::default()
    };
    let rendered = renderer
        .render(
            "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)",
            &options,
        )
        .expect("render");
    assert!(rendered.size.x > 400.0);
    assert!(rendered.size.y > 80.0);
    assert!(rendered.baseline > 0.0 && rendered.baseline < rendered.size.y);

    let vertices = rendered
        .shapes
        .iter()
        .map(|shape| match shape {
            typst_equations_egui::egui::Shape::Mesh(mesh) => mesh.vertices.len(),
            _ => 0,
        })
        .sum::<usize>();
    assert!(vertices > 0 && vertices < 100_000, "{vertices} vertices");
}

#[test]
fn display_and_inline_differ_in_layout() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let display = RenderOptions {
        display: true,
        ..Default::default()
    };
    let inline = RenderOptions {
        display: false,
        ..Default::default()
    };
    let display = renderer.render("sum_(i=1)^n i", &display).expect("display");
    let inline = renderer.render("sum_(i=1)^n i", &inline).expect("inline");
    assert!(display.size.y > inline.size.y);
    assert!(display.baseline > 0.0 && display.baseline < display.size.y);
    assert!(inline.baseline > 0.0 && inline.baseline < inline.size.y);
}

#[test]
fn empty_math_is_reported_as_empty_geometry() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let result = renderer.render("", &RenderOptions::default());
    assert!(
        matches!(result, Err(Error::Empty) | Err(Error::Compile(_))),
        "unexpected result: {result:?}"
    );
}

#[test]
fn invalid_options_are_rejected() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");

    let zero = RenderOptions {
        size_pt: 0.0,
        ..Default::default()
    };
    assert!(matches!(
        renderer.render("x", &zero),
        Err(Error::Options(_))
    ));

    let nan = RenderOptions {
        size_pt: f32::NAN,
        ..Default::default()
    };
    assert!(matches!(renderer.render("x", &nan), Err(Error::Options(_))));

    let infinite_width = RenderOptions {
        max_width: Some(f32::INFINITY),
        ..Default::default()
    };
    assert!(matches!(
        renderer.render("x", &infinite_width),
        Err(Error::Options(_))
    ));
}
