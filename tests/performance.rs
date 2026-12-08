use std::hint::black_box;
use std::time::{Duration, Instant};

use typst_equations_egui::{RenderOptions, TypstRenderer};

const FORMULAS: &[&str] = &[
    "x",
    "rho = m_i / V_gamma",
    "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)",
    "sum_(i=1)^n i^2 = (n(n+1)(2n+1))/6",
    "integral_0^infinity e^(-x^2) dif x = sqrt(pi)/2",
    "f(x) = cases(1 & \"if\" x > 0, 0 & \"otherwise\")",
    "lim_(n -> infinity) (1 + 1/n)^n = e",
    "hat(a) + tilde(b) + bar(c) + dot(d)",
    r"a &= b + c \ d &= e + f",
    r##"#text(fill: rgb("#ff0000"))[red] + #text(fill: rgb("#0000ff"))[blue]"##,
];

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn percentile(samples: &mut [Duration], p: f64) -> Duration {
    samples.sort_unstable();
    let index = ((samples.len() - 1) as f64 * p).round() as usize;
    samples[index]
}

#[test]
#[ignore = "geometry measurement; run with --nocapture"]
fn measure_vertex_counts() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions::default();
    let mut total = 0usize;
    for formula in FORMULAS {
        let rendered = renderer.render(formula, &options).expect("render");
        let vertices = rendered
            .shapes
            .iter()
            .map(|shape| match shape {
                typst_equations_egui::egui::Shape::Mesh(mesh) => mesh.vertices.len(),
                _ => 0,
            })
            .sum::<usize>();
        total += vertices;
        println!("{vertices:>7}  {formula}");
    }
    println!("{total:>7}  total");
}

#[test]
#[ignore = "performance measurement; run with --release -- --ignored --nocapture"]
fn measure_compile_and_cache_hit() {
    let mut renderer = TypstRenderer::with_stix().expect("STIX");
    let options = RenderOptions::default();

    let mut compile = Vec::new();
    for round in 0..5 {
        for (index, formula) in FORMULAS.iter().enumerate() {
            // Typst memoizes compilation in a process-wide `comemo` cache that
            // survives between renderers. Clear it so each sample is a real
            // compile rather than an internal cache hit.
            let math = format!("{formula} /* perf {round}-{index} */");
            comemo::evict(0);
            renderer.clear_cache();
            let start = Instant::now();
            let rendered = renderer.render(&math, &options).expect("compile");
            compile.push(start.elapsed());
            black_box(rendered);
        }
    }

    for formula in FORMULAS {
        let _ = renderer.render(formula, &options).expect("warm cache");
    }

    let mut hits = Vec::new();
    for _ in 0..50 {
        for formula in FORMULAS {
            let start = Instant::now();
            let rendered = renderer.render(formula, &options).expect("cache hit");
            hits.push(start.elapsed());
            black_box(rendered);
        }
    }

    let compile_p50 = percentile(&mut compile, 0.50);
    let compile_p95 = percentile(&mut compile, 0.95);
    let hit_p50 = percentile(&mut hits, 0.50);
    let hit_p95 = percentile(&mut hits, 0.95);

    println!(
        "compile: p50 {:.2} ms, p95 {:.2} ms over {} samples",
        millis(compile_p50),
        millis(compile_p95),
        compile.len()
    );
    println!(
        "cache hit (recolor + shape clone): p50 {:.3} ms, p95 {:.3} ms over {} samples",
        millis(hit_p50),
        millis(hit_p95),
        hits.len()
    );
}
