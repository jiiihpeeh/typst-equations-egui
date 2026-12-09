use std::collections::{HashMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};

use egui::{Color32, Response, Sense, Shape, Ui, Vec2};

#[cfg(feature = "full")]
use crate::engine::Engine;
#[cfg(not(feature = "full"))]
use crate::engine_lean::Engine;
use crate::error::Error;
#[cfg(all(
    feature = "full",
    any(not(feature = "svg-backend"), feature = "frame-backend")
))]
use crate::frame::frame_to_scene;
#[cfg(all(not(feature = "full"), feature = "equations"))]
use crate::frame_lean::frame_to_scene;
use crate::png::{PngImage, PngOptions};
use crate::svg::Scene;
#[cfg(all(
    feature = "full",
    feature = "svg-backend",
    not(feature = "frame-backend")
))]
use crate::svg::svg_to_scene;

/// Maximum accepted equation source length in bytes.
const MAX_SOURCE_BYTES: usize = 16 * 1024;
/// Maximum accepted bracket nesting depth in the equation source.
const MAX_NESTING_DEPTH: usize = 64;
/// Maximum number of compiled scenes kept in the cache.
const CACHE_MAX_ENTRIES: usize = 64;
/// Approximate maximum memory used by cached scenes.
const CACHE_MAX_BYTES: usize = 64 * 1024 * 1024;
/// SVG pixels are 96 DPI; Typst measurements are in 72 DPI points.
#[cfg(all(
    feature = "full",
    feature = "svg-backend",
    not(feature = "frame-backend")
))]
const SVG_TO_POINT_SCALE: f32 = 0.75;

/// Options for one render.
#[derive(Clone, Debug)]
pub struct RenderOptions {
    /// Em size in egui points.
    pub size_pt: f32,
    /// Display math or inline math.
    pub display: bool,
    /// Text color. `None` means black in [`TypstRenderer::render`] and the
    /// current UI text color in [`TypstRenderer::paint`]. The renderer produces
    /// a single-color mesh, so Typst fill colors are replaced by this value.
    pub color: Option<Color32>,
    /// Shrink the result if it is wider than this. Small results are never
    /// upscaled, and non-positive values disable scaling.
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

/// A rendered formula. The shapes are in egui points and start at the padding
/// around `(0, 0)`.
#[derive(Clone, Debug)]
pub struct RenderedMath {
    /// Vector geometry for the formula, already cropped and recolored.
    pub shapes: Vec<Shape>,
    /// Measured size of the geometry, including padding.
    pub size: Vec2,
    /// Distance from the top of the geometry to the math baseline, in egui
    /// points. Use this to align inline math with surrounding text.
    pub baseline: f32,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    math: String,
    size_bits: u32,
    display: bool,
}

struct CacheEntry {
    scene: Scene,
    bytes: usize,
}

struct SceneCache {
    entries: HashMap<CacheKey, CacheEntry>,
    order: VecDeque<CacheKey>,
    bytes: usize,
}

impl SceneCache {
    fn new() -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            bytes: 0,
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn get(&mut self, key: &CacheKey) -> Option<&Scene> {
        if !self.entries.contains_key(key) {
            return None;
        }
        self.touch(key);
        self.entries.get(key).map(|entry| &entry.scene)
    }

    fn insert(&mut self, key: CacheKey, scene: Scene) {
        let bytes = scene.byte_size();
        // A single scene larger than the whole budget would immediately evict
        // itself; don't pretend it is cached.
        if bytes > CACHE_MAX_BYTES {
            return;
        }

        if let Some(old) = self.entries.remove(&key) {
            self.bytes = self.bytes.saturating_sub(old.bytes);
            self.order.retain(|candidate| candidate != &key);
        }

        self.bytes += bytes;
        self.order.push_back(key.clone());
        self.entries.insert(key, CacheEntry { scene, bytes });

        while self.entries.len() > CACHE_MAX_ENTRIES || self.bytes > CACHE_MAX_BYTES {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(entry) = self.entries.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(entry.bytes);
            }
        }
    }

    fn touch(&mut self, key: &CacheKey) {
        self.order.retain(|candidate| candidate != key);
        self.order.push_back(key.clone());
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.bytes = 0;
    }
}

/// Experimental Typst equation renderer.
pub struct TypstRenderer {
    engine: Engine,
    cache: SceneCache,
}

impl TypstRenderer {
    /// Create a renderer from raw OpenType font bytes. The first font is used
    /// as the base math font; any further fonts are registered as fallbacks.
    pub fn new<I, F>(fonts: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = F>,
        F: AsRef<[u8]>,
    {
        Ok(Self {
            engine: Engine::new(fonts)?,
            cache: SceneCache::new(),
        })
    }

    /// Create a renderer using the bundled STIX Two Math face.
    #[cfg(feature = "stix")]
    pub fn with_stix() -> Result<Self, Error> {
        static FONT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        let font = FONT.get_or_init(|| {
            fdeflate::decompress_to_vec(include_bytes!("../assets/STIXTwoMath-Regular.otf.deflate"))
                .unwrap_or_else(|error| panic!("bundled STIX font is corrupt: {error:?}"))
        });
        Self::new([font.as_slice()])
    }

    /// The font family selected from the first supplied font.
    pub fn font_family(&self) -> &str {
        self.engine.family()
    }

    /// All font families registered with Typst, in fallback order.
    pub fn font_families(&self) -> impl Iterator<Item = &str> {
        self.engine.families().iter().map(String::as_str)
    }

    /// Render one Typst equation (math source) into egui geometry.
    pub fn render(&mut self, math: &str, options: &RenderOptions) -> Result<RenderedMath, Error> {
        validate_math(math)?;
        validate_options(options)?;

        let key = CacheKey {
            math: math.to_string(),
            size_bits: options.size_pt.to_bits(),
            display: options.display,
        };
        let color = options.color.unwrap_or(Color32::BLACK);

        if let Some(scene) = self.cache.get(&key) {
            return Ok(rendered_from(scene, color, options.max_width));
        }

        let scene = self.scene(math, options)?;
        let rendered = rendered_from(&scene, color, options.max_width);
        self.cache.insert(key, scene);
        Ok(rendered)
    }

    /// Compile one equation into its internal vector scene.
    ///
    /// Typst and the SVG converters are not designed to be panic-free for every
    /// possible input. Catch an unwind here so a malformed formula becomes an
    /// `Error` instead of taking down the caller's UI thread.
    fn scene(&self, math: &str, options: &RenderOptions) -> Result<Scene, Error> {
        match catch_unwind(AssertUnwindSafe(|| self.scene_inner(math, options))) {
            Ok(result) => result,
            Err(payload) => Err(Error::Panic(panic_message(payload))),
        }
    }

    fn scene_inner(&self, math: &str, options: &RenderOptions) -> Result<Scene, Error> {
        #[cfg(all(
            feature = "full",
            feature = "svg-backend",
            not(feature = "frame-backend")
        ))]
        {
            let output = self.engine.svg(math, options.size_pt, options.display)?;
            svg_to_scene(&output.svg, SVG_TO_POINT_SCALE, output.baseline)
        }
        #[cfg(all(not(feature = "full"), feature = "equations"))]
        {
            let (frame, baseline) =
                self.engine
                    .compile_frame(math, options.size_pt, options.display)?;
            frame_to_scene(&frame, baseline)
        }
        #[cfg(all(
            feature = "full",
            any(not(feature = "svg-backend"), feature = "frame-backend")
        ))]
        {
            let (document, baseline) =
                self.engine
                    .compile(math, options.size_pt, options.display)?;
            let page = document
                .pages()
                .first()
                .ok_or_else(|| Error::Compile("Typst produced no pages".to_string()))?;
            frame_to_scene(&page.frame, baseline)
        }
    }

    /// Render and paint into a `Ui`, centered horizontally.
    ///
    /// The returned shapes are raw triangle meshes. Smooth glyph edges require
    /// anti-aliasing from the rendering backend; the examples enable 4× MSAA.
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
        for mut shape in rendered.shapes {
            shape.translate(rect.min.to_vec2());
            ui.painter().add(shape);
        }
        Ok(response)
    }

    /// Export the equation as a standalone SVG document.
    ///
    /// The SVG is generated from the same vector paths as the egui output in
    /// every build, so it does not require the `svg-backend` feature.
    /// `options.color` is used as the text color, and `options.max_width` is
    /// ignored (the export keeps the natural equation size).
    pub fn render_svg(&self, math: &str, options: &RenderOptions) -> Result<String, Error> {
        validate_math(math)?;
        validate_options(options)?;
        let scene = self.scene(math, options)?;
        Ok(scene.svg(options.color.unwrap_or(Color32::BLACK)))
    }

    /// Export the equation as a PNG image.
    ///
    /// `options.color` is used as the text color and `options.max_width` is
    /// ignored. `png.background` controls transparency and `png.scale` controls
    /// the output resolution. Like the SVG export, this works in every build.
    pub fn render_png(
        &self,
        math: &str,
        options: &RenderOptions,
        png: &PngOptions,
    ) -> Result<PngImage, Error> {
        validate_math(math)?;
        validate_options(options)?;
        let scene = self.scene(math, options)?;
        scene.png(options.color.unwrap_or(Color32::BLACK), png)
    }

    /// Number of compiled scenes currently cached. Intended for diagnostics
    /// and tests.
    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    /// Drop all compiled scenes.
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
}

fn rendered_from(scene: &Scene, color: Color32, max_width: Option<f32>) -> RenderedMath {
    let mut shapes = scene.shapes(color);
    let mut size = scene.size;
    let mut baseline = scene.baseline;

    if let Some(max_width) = max_width
        && max_width.is_finite()
        && max_width > 0.0
        && size.x > max_width
        && size.x > 0.0
    {
        let factor = max_width / size.x;
        for shape in &mut shapes {
            shape.transform(egui::emath::TSTransform::new(Vec2::ZERO, factor));
        }
        size *= factor;
        baseline *= factor;
    }

    RenderedMath {
        shapes,
        size,
        baseline,
    }
}

fn validate_math(math: &str) -> Result<(), Error> {
    let len = math.len();
    if len > MAX_SOURCE_BYTES {
        return Err(Error::SourceTooLong {
            len,
            max: MAX_SOURCE_BYTES,
        });
    }

    let mut depth = 0usize;
    let mut deepest = 0usize;
    for byte in math.bytes() {
        match byte {
            b'(' | b'[' | b'{' => {
                depth += 1;
                deepest = deepest.max(depth);
                if deepest > MAX_NESTING_DEPTH {
                    return Err(Error::SourceTooDeep {
                        depth: deepest,
                        max: MAX_NESTING_DEPTH,
                    });
                }
            }
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}

fn validate_options(options: &RenderOptions) -> Result<(), Error> {
    if !options.size_pt.is_finite() || options.size_pt <= 0.0 {
        return Err(Error::Options(format!(
            "size_pt must be positive and finite, got {}",
            options.size_pt
        )));
    }
    if let Some(max_width) = options.max_width
        && !max_width.is_finite()
    {
        return Err(Error::Options(format!(
            "max_width must be finite, got {max_width}"
        )));
    }
    Ok(())
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown panic payload".to_string()
    }
}

#[cfg(all(test, feature = "stix"))]
mod tests {
    use super::*;

    #[test]
    fn cache_hits_do_not_grow_and_color_is_free() {
        let mut renderer = TypstRenderer::with_stix().expect("STIX");
        let options = RenderOptions::default();
        let red = RenderOptions {
            color: Some(Color32::RED),
            ..options.clone()
        };
        let blue = RenderOptions {
            color: Some(Color32::BLUE),
            ..options.clone()
        };

        let _ = renderer.render("a + b", &red).expect("first render");
        assert_eq!(renderer.cache_len(), 1);
        let _ = renderer.render("a + b", &blue).expect("second render");
        assert_eq!(renderer.cache_len(), 1, "color must not be part of the key");
    }

    #[test]
    fn cache_separates_size_and_display_mode() {
        let mut renderer = TypstRenderer::with_stix().expect("STIX");
        let _ = renderer
            .render("a + b", &RenderOptions::default())
            .expect("render");
        assert_eq!(renderer.cache_len(), 1);

        let larger = RenderOptions {
            size_pt: 40.0,
            ..Default::default()
        };
        let _ = renderer.render("a + b", &larger).expect("larger render");
        assert_eq!(renderer.cache_len(), 2);

        let inline = RenderOptions {
            display: false,
            ..Default::default()
        };
        let _ = renderer.render("a + b", &inline).expect("inline render");
        assert_eq!(renderer.cache_len(), 3);

        let _ = renderer.render("a + b", &larger).expect("cache hit");
        assert_eq!(renderer.cache_len(), 3);
    }

    #[test]
    fn max_width_does_not_recompile() {
        let mut renderer = TypstRenderer::with_stix().expect("STIX");
        let _ = renderer
            .render("a + b + c + d", &RenderOptions::default())
            .expect("render");
        let narrow = RenderOptions {
            max_width: Some(10.0),
            ..Default::default()
        };
        let _ = renderer.render("a + b + c + d", &narrow).expect("render");
        assert_eq!(renderer.cache_len(), 1);
    }

    #[test]
    fn cache_is_bounded() {
        let mut renderer = TypstRenderer::with_stix().expect("STIX");
        for i in 0..(CACHE_MAX_ENTRIES + 8) {
            let math = format!("x + {i}");
            let _ = renderer
                .render(&math, &RenderOptions::default())
                .expect("render");
        }
        assert!(renderer.cache_len() <= CACHE_MAX_ENTRIES);
        renderer.clear_cache();
        assert_eq!(renderer.cache_len(), 0);
    }

    #[test]
    fn rejects_oversized_source() {
        let mut renderer = TypstRenderer::with_stix().expect("STIX");
        let math = "x".repeat(MAX_SOURCE_BYTES + 1);
        assert!(matches!(
            renderer.render(&math, &RenderOptions::default()),
            Err(Error::SourceTooLong { .. })
        ));
    }

    #[test]
    fn rejects_deep_nesting() {
        let mut renderer = TypstRenderer::with_stix().expect("STIX");
        let math = format!(
            "{}x{}",
            "(".repeat(MAX_NESTING_DEPTH + 1),
            ")".repeat(MAX_NESTING_DEPTH + 1)
        );
        assert!(matches!(
            renderer.render(&math, &RenderOptions::default()),
            Err(Error::SourceTooDeep { .. })
        ));
    }

    #[test]
    fn rejects_invalid_size() {
        let mut renderer = TypstRenderer::with_stix().expect("STIX");
        let options = RenderOptions {
            size_pt: 0.0,
            ..Default::default()
        };
        assert!(matches!(
            renderer.render("x", &options),
            Err(Error::Options(_))
        ));
    }
}
