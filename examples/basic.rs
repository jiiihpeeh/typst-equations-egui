use eframe::egui;
use typst_egui::{RenderOptions, TypstRenderer};

struct Demo {
    math: String,
    renderer: TypstRenderer,
    options: RenderOptions,
}

impl Demo {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Self {
            math: "delta rho = sqrt((delta V_gamma^2 m_i^2)/V_gamma^4 + (delta m_i^2)/V_gamma^2)"
                .to_string(),
            renderer: TypstRenderer::with_stix().expect("STIX font"),
            options: RenderOptions {
                size_pt: 28.0,
                display: true,
                color: None,
                max_width: None,
            },
        }
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("typst-egui");
            ui.label("Experimental Typst math → vector egui meshes");
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::multiline(&mut self.math)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Monospace),
            );
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.options.display, "Display math");
                ui.add(egui::Slider::new(&mut self.options.size_pt, 12.0..=64.0).text("size (pt)"));
            });
            ui.separator();
            match self.renderer.paint(ui, &self.math, &self.options) {
                Ok(_) => {}
                Err(error) => {
                    ui.colored_label(egui::Color32::from_rgb(220, 90, 90), error.to_string());
                }
            }
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(
                    "Native-only prototype: fills, strokes, groups and glyph outlines; \
                     clips/gradients are not implemented yet.",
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
            .with_title("typst-egui demo")
            .with_inner_size([900.0, 650.0]),
        ..Default::default()
    };
    eframe::run_native(
        "typst-egui demo",
        options,
        Box::new(|cc| Ok(Box::new(Demo::new(cc)))),
    )
}
