//! Inline math with an explicit baseline marker.
//!
//! Run with `cargo run --example inline`.

use eframe::egui;
use typst_equations_egui::{RenderOptions, TypstRenderer};

struct Demo {
    renderer: TypstRenderer,
    size_pt: f32,
}

impl Demo {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Self {
            renderer: TypstRenderer::with_stix().expect("STIX font"),
            size_pt: 22.0,
        }
    }

    /// Render `math` as an inline widget and draw a red line at its baseline.
    fn inline_math(&mut self, ui: &mut egui::Ui, math: &str) {
        let options = RenderOptions {
            size_pt: self.size_pt,
            display: false,
            color: Some(ui.visuals().text_color()),
            max_width: None,
        };
        let rendered = match self.renderer.render(math, &options) {
            Ok(rendered) => rendered,
            Err(error) => {
                ui.colored_label(egui::Color32::from_rgb(220, 90, 90), error.to_string());
                return;
            }
        };

        let text_height = ui.text_style_height(&egui::TextStyle::Body);
        let line_height = text_height.max(rendered.size.y) + 6.0;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(rendered.size.x, line_height),
            egui::Sense::hover(),
        );

        // Approximate the baseline of a normal egui text row. This keeps the
        // formula roughly aligned with neighboring labels.
        let baseline = rect.top() + (line_height - text_height) * 0.5 + text_height * 0.8;
        let origin = egui::pos2(rect.left(), baseline - rendered.baseline);
        for mut shape in rendered.shapes {
            shape.translate(origin.to_vec2());
            ui.painter().add(shape);
        }

        let marker = egui::Color32::from_rgb(210, 80, 80);
        ui.painter().line_segment(
            [
                egui::pos2(rect.left(), baseline),
                egui::pos2(rect.right(), baseline),
            ],
            egui::Stroke::new(1.0, marker),
        );
        ui.painter().text(
            egui::pos2(rect.left(), baseline - 2.0),
            egui::Align2::LEFT_BOTTOM,
            "baseline",
            egui::FontId::proportional(9.0),
            marker,
        );

        // Keep the cache bounded while the size slider is being dragged.
        if self.renderer.cache_len() > 32 {
            self.renderer.clear_cache();
        }
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("typst-equations-egui inline math");
            ui.label("Vector formulas aligned to the reported baseline (red line).");
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.size_pt, 12.0..=48.0)
                    .text("em size (pt)")
                    .clamping(egui::SliderClamping::Always),
            );
            ui.separator();
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                ui.label("The value");
                self.inline_math(ui, "rho = m_i / V_gamma");
                ui.label("is computed from");
                self.inline_math(ui, "m_i / V_gamma");
                ui.label("and the uncertainty follows from");
                self.inline_math(ui, "sqrt((delta m)^2 + (delta V)^2)");
                ui.label("in the usual way.");
            });

            ui.add_space(16.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Inline large operators:");
                self.inline_math(ui, "sum_(i=1)^n i^2");
                ui.label("stays in text style, while");
                self.inline_math(ui, "integral_0^1 x^2 dif x");
                ui.label("uses the same measured baseline.");
            });

            ui.add_space(24.0);
            ui.label(
                egui::RichText::new(
                    "`paint` centers display math; `render` exposes `size` and `baseline` \
                     so callers can build their own inline layout.",
                )
                .small()
                .weak(),
            );
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("typst-equations-egui inline demo")
            .with_inner_size([900.0, 600.0]),
        // Vector meshes need MSAA for smooth glyph edges.
        multisampling: 4,
        ..Default::default()
    };
    eframe::run_native(
        "typst-equations-egui inline demo",
        options,
        Box::new(|cc| Ok(Box::new(Demo::new(cc)))),
    )
}
