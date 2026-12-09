//! Parser/backend parity checks between the vendor and lean crate trees.
//!
//! These tests are only enabled when both backends are compiled and the frame
//! backend is available. They compare the produced scenes directly.

#![cfg(all(
    test,
    feature = "full",
    feature = "equations",
    feature = "stix",
    feature = "frame-backend"
))]

use crate::frame::frame_to_scene as vendor_frame_to_scene;
use crate::frame_lean::frame_to_scene as lean_frame_to_scene;
use crate::svg::Scene;
use crate::{engine, engine_lean};

const FORMULAS: &[&str] = &[
    "rho = m_i / V_gamma",
    "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)",
    "sum_(i=1)^n i^2 = (n(n+1)(2n+1))/6",
    "integral_0^infinity e^(-x^2) dif x = sqrt(pi)/2",
    "f(x) = cases(1 & \"if\" x > 0, 0 & \"otherwise\")",
    "mat(1, 2; 3, 4)",
    "lim_(n -> infinity) (1 + 1/n)^n = e",
    "hat(a) + tilde(b) + bar(c) + dot(d)",
    r"a &= b + c \ d &= e + f",
];

fn assert_same_scene(formula: &str, vendor: &Scene, lean: &Scene) {
    assert!(
        (vendor.size.x - lean.size.x).abs() < 0.01,
        "{formula}: width {} vs {}",
        vendor.size.x,
        lean.size.x
    );
    assert!(
        (vendor.size.y - lean.size.y).abs() < 0.01,
        "{formula}: height {} vs {}",
        vendor.size.y,
        lean.size.y
    );
    assert!(
        (vendor.baseline - lean.baseline).abs() < 0.01,
        "{formula}: baseline {} vs {}",
        vendor.baseline,
        lean.baseline
    );
    assert_eq!(
        vendor.vertices.len(),
        lean.vertices.len(),
        "{formula}: vertex count"
    );
    assert_eq!(
        vendor.indices.len(),
        lean.indices.len(),
        "{formula}: index count"
    );
}

#[test]
fn vendor_and_lean_scenes_match() {
    let vendor =
        engine::Engine::new([include_bytes!("../assets/STIXTwoMath-Regular.otf").as_slice()])
            .expect("vendor STIX");
    let lean =
        engine_lean::Engine::new([include_bytes!("../assets/STIXTwoMath-Regular.otf").as_slice()])
            .expect("lean STIX");

    for formula in FORMULAS {
        let (vendor_document, vendor_baseline) =
            vendor.compile(formula, 24.0, true).expect("vendor compile");
        let vendor_page = vendor_document.pages().first().expect("vendor page");
        let vendor_scene =
            vendor_frame_to_scene(&vendor_page.frame, vendor_baseline).expect("vendor scene");

        let (lean_document, lean_baseline) =
            lean.compile(formula, 24.0, true).expect("lean compile");
        let lean_page = lean_document.pages().first().expect("lean page");
        let lean_scene = lean_frame_to_scene(&lean_page.frame, lean_baseline).expect("lean scene");

        assert_same_scene(formula, &vendor_scene, &lean_scene);
    }
}
