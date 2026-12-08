use typst_equations_egui::{RenderOptions, RenderedMath, TypstRenderer};

/// A representative slice of Typst math, chosen to exercise glyph outlines,
/// fractions, radicals, scripts, large operators, accents, text and colors.
const CORPUS: &[(&str, &str)] = &[
    ("fraction", "rho = m_i / V_gamma"),
    (
        "nested fraction",
        "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)",
    ),
    ("greek", "alpha + beta + gamma + delta + Delta + Omega"),
    ("scripts", "x_i^2 + y_(i+1)^(n-1) + z_1^2"),
    ("roots", "sqrt(a + sqrt(b + sqrt(c)))"),
    ("sum", "sum_(i=1)^n i^2 = (n(n+1)(2n+1))/6"),
    (
        "integral",
        "integral_0^infinity e^(-x^2) dif x = sqrt(pi)/2",
    ),
    ("accents", "hat(a) + tilde(b) + bar(c) + dot(d) + macron(e)"),
    ("operators", "a <= b != c >= d, quad x -> y => z"),
    ("alignment", r"a &= b + c \ d &= e + f"),
    ("text", r#"x = text("speed") / text("time")"#),
    (
        "raw",
        r#"#{ show raw: set text(font: "STIX Two Math"); raw("let x = 1", lang: "typ") }"#,
    ),
    ("cmyk", r##"#text(fill: cmyk(10%, 20%, 30%, 5%))[x] + y"##),
    (
        "color",
        r##"#text(fill: rgb("#ff0000"))[red] + #text(fill: rgb("#0000ff"))[blue]"##,
    ),
    ("spacing", "a thin b med c thick d quad e wide f"),
    ("cases", "f(x) = cases(1 & \"if\" x > 0, 0 & \"otherwise\")"),
    ("matrix", "mat(1, 2; 3, 4)"),
    ("limits", "lim_(n -> infinity) (1 + 1/n)^n = e"),
    ("brackets", "(a + b) [c + d] {e + f}"),
    ("primes", "f'(x) + g''(x) + h''' (x)"),
    ("vectors", "arrow(v) dot arrow(w) = abs(v) abs(w) cos theta"),
    ("sets", "x in RR,quad y in NN,quad z in CC"),
    ("logic", "forall x in RR: x^2 >= 0"),
];

fn assert_sane(name: &str, rendered: &RenderedMath) {
    assert!(
        rendered.size.x.is_finite() && rendered.size.x > 0.0,
        "{name}: bad width {:?}",
        rendered.size
    );
    assert!(
        rendered.size.y.is_finite() && rendered.size.y > 0.0,
        "{name}: bad height {:?}",
        rendered.size
    );
    assert!(rendered.baseline.is_finite(), "{name}: non-finite baseline");
    assert!(
        rendered.baseline >= 0.0 && rendered.baseline <= rendered.size.y + 0.01,
        "{name}: baseline {} outside 0..={}",
        rendered.baseline,
        rendered.size.y
    );

    let mut vertices = 0usize;
    for shape in &rendered.shapes {
        match shape {
            typst_equations_egui::egui::Shape::Mesh(mesh) => {
                assert!(!mesh.indices.is_empty(), "{name}: empty mesh");
                assert_eq!(
                    mesh.indices.len() % 3,
                    0,
                    "{name}: index count is not a triangle list"
                );
                for &index in &mesh.indices {
                    assert!(
                        (index as usize) < mesh.vertices.len(),
                        "{name}: index {index} out of bounds"
                    );
                }
                for vertex in &mesh.vertices {
                    assert!(
                        vertex.pos.x.is_finite() && vertex.pos.y.is_finite(),
                        "{name}: non-finite vertex {:?}",
                        vertex.pos
                    );
                    vertices += 1;
                }
            }
            _ => panic!("{name}: unexpected shape variant"),
        }
    }
    assert!(vertices > 0, "{name}: no vertices");
    assert!(
        vertices < 50_000,
        "{name}: unexpectedly dense tessellation ({vertices} vertices)"
    );
}

#[test]
fn corpus_renders_to_finite_geometry() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    for (name, math) in CORPUS {
        let rendered = renderer
            .render(math, &RenderOptions::default())
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_sane(name, &rendered);
    }
}

#[test]
fn corpus_renders_inline_too() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions {
        display: false,
        size_pt: 16.0,
        ..Default::default()
    };
    for (name, math) in CORPUS {
        let rendered = renderer
            .render(math, &options)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_sane(name, &rendered);
    }
}
