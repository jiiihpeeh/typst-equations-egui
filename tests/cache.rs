use typst_equations_egui::{RenderOptions, TypstRenderer};

#[test]
fn repeated_render_hits_the_cache() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions::default();
    let _ = renderer.render("a + b", &options).expect("first");
    assert_eq!(renderer.cache_len(), 1);
    let _ = renderer.render("a + b", &options).expect("second");
    assert_eq!(renderer.cache_len(), 1);
}

#[test]
fn different_math_uses_a_new_entry() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions::default();
    let _ = renderer.render("a + b", &options).expect("first");
    let _ = renderer.render("a - b", &options).expect("second");
    assert_eq!(renderer.cache_len(), 2);
}

#[test]
fn color_changes_reuse_the_compiled_scene() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    for color in [
        egui::Color32::RED,
        egui::Color32::GREEN,
        egui::Color32::BLUE,
    ] {
        let options = RenderOptions {
            color: Some(color),
            ..Default::default()
        };
        let rendered = renderer.render("a + b", &options).expect("render");
        let vertex_color = rendered
            .shapes
            .iter()
            .find_map(|shape| match shape {
                egui::Shape::Mesh(mesh) => mesh.vertices.first().map(|vertex| vertex.color),
                _ => None,
            })
            .expect("mesh");
        assert_eq!(vertex_color, color);
    }
    assert_eq!(renderer.cache_len(), 1);
}

#[test]
fn clear_cache_drops_everything() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions::default();
    let _ = renderer.render("a + b", &options).expect("render");
    assert_eq!(renderer.cache_len(), 1);
    renderer.clear_cache();
    assert_eq!(renderer.cache_len(), 0);
}

#[cfg(feature = "svg-backend")]
#[test]
fn svg_rendering_does_not_populate_the_scene_cache() {
    let renderer = TypstRenderer::with_stix().expect("STIX");
    let svg = renderer
        .render_svg("a + b", &RenderOptions::default())
        .expect("svg");
    assert!(svg.contains("<svg"));
    assert_eq!(renderer.cache_len(), 0);
}
