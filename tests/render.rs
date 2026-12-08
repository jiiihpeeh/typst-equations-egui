use typst_equations_egui::{PngOptions, RenderOptions, TypstRenderer};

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

#[test]
fn svg_export_works_in_every_build() {
    let renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions {
        size_pt: 20.0,
        color: Some(typst_equations_egui::egui::Color32::from_rgb(255, 0, 0)),
        ..Default::default()
    };
    let svg = renderer
        .render_svg("a^2 + b^2 = c^2", &options)
        .expect("svg");
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));
    assert!(svg.contains("#ff0000"));
    assert!(svg.contains("width=") && svg.contains("height="));
}

#[test]
fn png_export_decodes() {
    let renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions {
        size_pt: 20.0,
        ..Default::default()
    };
    let image = renderer
        .render_png(
            "a^2 + b^2 = c^2",
            &options,
            &PngOptions {
                scale: 2.0,
                background: None,
            },
        )
        .expect("png");

    assert_eq!(&image.data[..8], b"\x89PNG\r\n\x1a\n");

    let decoder = png::Decoder::new(std::io::Cursor::new(&image.data));
    let mut reader = decoder.read_info().expect("png header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("buffer size")];
    let info = reader.next_frame(&mut buffer).expect("png frame");
    buffer.truncate(info.buffer_size());

    assert_eq!(info.width, image.width);
    assert_eq!(info.height, image.height);
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert!(buffer.iter().any(|&channel| channel != 0));
    assert!(
        buffer
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] == 255),
        "the glyph interiors should be opaque"
    );
}

#[test]
fn png_background_is_opaque() {
    let renderer = TypstRenderer::with_stix().expect("STIX");
    let image = renderer
        .render_png(
            "x",
            &RenderOptions::default(),
            &PngOptions {
                scale: 1.0,
                background: Some(typst_equations_egui::egui::Color32::WHITE),
            },
        )
        .expect("png");

    let decoder = png::Decoder::new(std::io::Cursor::new(&image.data));
    let mut reader = decoder.read_info().expect("png header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("buffer size")];
    reader.next_frame(&mut buffer).expect("png frame");

    assert!(
        buffer
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 255),
        "every pixel should be opaque with an opaque background"
    );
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
