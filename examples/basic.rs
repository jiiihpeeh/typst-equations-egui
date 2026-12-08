use eframe::egui;
use typst_equations_egui::{RenderOptions, TypstRenderer};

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
            ui.heading("typst-equations-egui");
            ui.label("Experimental Typst equations -> vector egui meshes");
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
                let mut dark = ui.visuals().dark_mode;
                if ui.checkbox(&mut dark, "Dark theme").changed() {
                    ui.ctx().set_visuals(if dark {
                        egui::Visuals::dark()
                    } else {
                        egui::Visuals::light()
                    });
                }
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
                egui::RichText::new(format!(
                    "Font: {} · {} cached scene(s)",
                    self.renderer.font_family(),
                    self.renderer.cache_len()
                ))
                .small()
                .weak(),
            );
            ui.label(
                egui::RichText::new(
                    "Native-only prototype: fills, strokes, groups and glyph outlines; \
                     clips, masks, filters, gradients and patterns are rejected with an error.",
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
            .with_title("typst-equations-egui demo")
            .with_inner_size([900.0, 650.0]),
        // Vector meshes need MSAA for smooth glyph edges.
        multisampling: 4,
        ..Default::default()
    };
    eframe::run_native(
        "typst-equations-egui demo",
        options,
        Box::new(|cc| Ok(Box::new(Demo::new(cc)))),
    )
}
