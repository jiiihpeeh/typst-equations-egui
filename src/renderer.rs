use std::collections::HashMap;

use egui::{Color32, Pos2, Response, Sense, Shape, Ui, Vec2};

use crate::engine::Engine;
use crate::error::Error;
use crate::svg::{Scene, svg_to_scene};

/// Options for one render.
#[derive(Clone, Debug)]
pub struct RenderOptions {
    /// Em size in egui points.
    pub size_pt: f32,
    /// Display math or inline math.
    pub display: bool,
    /// Text color. `None` means black in [`TypstRenderer::render`] and the
    /// current UI text color in [`TypstRenderer::paint`].
    pub color: Option<Color32>,
    /// Shrink the result if it is wider than this.
    pub max_width: Option<f32>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            size_pt: 24.0,
            display: true,
            color: None,
            max_width: None,
        }
    }
}

/// A rendered formula. The shapes are in egui points and start near (0, 0).
#[derive(Clone)]
pub struct RenderedMath {
    pub shapes: Vec<Shape>,
    pub size: Vec2,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    math: String,
    size_bits: u32,
    display: bool,
}

/// Experimental Typst math renderer.
pub struct TypstRenderer {
    engine: Engine,
    cache: HashMap<CacheKey, Scene>,
}

impl TypstRenderer {
    /// Create a renderer from raw OpenType font bytes. The first font is used
    /// as the base math font.
    pub fn new(fonts: impl IntoIterator<Item = &'static [u8]>) -> Result<Self, Error> {
        Ok(Self {
            engine: Engine::new(fonts)?,
            cache: HashMap::new(),
        })
    }

    /// Create a renderer using the bundled STIX Two Math face.
    #[cfg(feature = "stix")]
    pub fn with_stix() -> Result<Self, Error> {
        Self::new([include_bytes!("../assets/STIXTwoMath-Regular.otf").as_slice()])
    }

    /// The font family selected from the first supplied font.
    pub fn font_family(&self) -> &str {
        self.engine.family()
    }

    /// Render a Typst math expression into egui geometry.
    pub fn render(&mut self, math: &str, options: &RenderOptions) -> Result<RenderedMath, Error> {
        let key = CacheKey {
            math: math.to_string(),
            size_bits: options.size_pt.to_bits(),
            display: options.display,
        };

        if !self.cache.contains_key(&key) {
            let svg = self.engine.svg(math, options.size_pt, options.display)?;
            let scene = svg_to_scene(&svg, 0.75)?;
            self.cache.insert(key.clone(), scene);
        }

        let scene = self.cache.get(&key).expect("scene inserted above");
        let color = options.color.unwrap_or(Color32::BLACK);
        let mut shapes = scene.shapes(color);
        let mut size = scene.size;

        if let Some(max_width) = options.max_width
            && size.x > max_width
            && size.x > 0.0
        {
            let factor = max_width / size.x;
            for shape in &mut shapes {
                shape.transform(egui::emath::TSTransform::new(Vec2::ZERO, factor));
            }
            size *= factor;
        }

        Ok(RenderedMath { shapes, size })
    }

    /// Render and paint into a `Ui`, centered horizontally.
    pub fn paint(
        &mut self,
        ui: &mut Ui,
        math: &str,
        options: &RenderOptions,
    ) -> Result<Response, Error> {
        let mut options = options.clone();
        if options.color.is_none() {
            options.color = Some(ui.visuals().text_color());
        }
        if options.max_width.is_none() {
            options.max_width = Some(ui.available_width());
        }
        let rendered = self.render(math, &options)?;
        let (rect, response) = ui.allocate_exact_size(rendered.size, Sense::hover());
        let origin = Pos2::new(rect.center().x - rendered.size.x / 2.0, rect.min.y);
        for mut shape in rendered.shapes {
            shape.translate(origin.to_vec2());
            ui.painter().add(shape);
        }
        Ok(response)
    }

    /// Return the intermediate SVG instead of egui geometry.
    pub fn render_svg(&self, math: &str, size_pt: f32, display: bool) -> Result<String, Error> {
        self.engine.svg(math, size_pt, display)
    }

    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
}
