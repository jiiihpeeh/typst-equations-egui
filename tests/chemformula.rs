//! Chemformula package smoke tests. The package is embedded as a prelude, so
//! equations can call `ch(...)` directly without an import.

#![cfg(feature = "chemformula")]

use typst_equations_egui::{RenderOptions, TypstRenderer};

const FORMULAS: &[&str] = &[
    r#"ch("H2O")"#,
    r#"ch("Sb2O3")"#,
    r#"ch("CO2 + C -> 2 CO")"#,
    r#"ch("Hg^2+ ->[I^-] HgI2 ->[I^-] [Hg^II I4]^2-")"#,
    r#"ch("^227_90 Th+")"#,
    r#"ch("CrO4^2-")"#,
    r#"ch("CH3--CH2--O-Na+")"#,
    r#"ch("HC~~CH")"#,
    r#"ch("SO4^2- + Ba^2+ -> BaSO4 v")"#,
];

#[test]
fn renders_chemformula_examples() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions::default();

    for formula in FORMULAS {
        let rendered = renderer
            .render(formula, &options)
            .unwrap_or_else(|error| panic!("{formula}: {error}"));
        assert!(!rendered.shapes.is_empty(), "{formula}: no shapes");
        assert!(
            rendered.size.x.is_finite() && rendered.size.x > 0.0,
            "{formula}: bad width"
        );
        assert!(
            rendered.size.y.is_finite() && rendered.size.y > 0.0,
            "{formula}: bad height"
        );
        assert!(rendered.baseline.is_finite(), "{formula}: bad baseline");
    }
}
