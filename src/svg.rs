use std::fmt::Write as _;

use egui::{Color32, Pos2, Shape, Vec2};
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillTessellator, StrokeOptions, StrokeTessellator, VertexBuffers,
};
#[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
use tiny_skia_path::{Path as SkPath, Transform};

use crate::error::Error;

/// Upper bound on tessellated vertices per formula. This keeps a pathological
/// expression from allocating unbounded memory before it is rejected.
const MAX_VERTICES: usize = 1_000_000;

/// Padding around the cropped geometry, in egui points.
const PADDING: f32 = 2.0;

/// Flattening tolerance for Bézier curves, in egui points. The lyon default is
/// `0.1`, which becomes visible on large display equations. At `0.01` a curve
/// stays well below one physical pixel even on high-DPI screens, while the
/// extra vertex count is still small for equation-sized geometry.
const TESSELLATION_TOLERANCE: f32 = 0.01;

/// A color-independent vector scene. Text color is applied when a `Shape` is
/// produced, so changing themes does not require recompiling Typst.
#[derive(Clone)]
pub(crate) struct Scene {
    pub(crate) vertices: Vec<egui::epaint::Vertex>,
    pub(crate) indices: Vec<u32>,
    paths: Vec<PathOp>,
    /// Translation applied to the tessellated vertices while cropping.
    offset: Vec2,
    pub(crate) size: Vec2,
    /// Distance from the top of the cropped scene to the math baseline.
    pub(crate) baseline: f32,
}

/// One fill or stroke operation, kept before tessellation so the scene can also
/// be written back out as a resolution-independent SVG.
#[derive(Clone)]
struct PathOp {
    path: lyon_tessellation::path::Path,
    style: PathStyle,
    alpha: f32,
}

#[derive(Clone, Copy)]
enum PathStyle {
    Fill(lyon_tessellation::FillRule),
    Stroke {
        width: f32,
        cap: lyon_tessellation::LineCap,
        join: lyon_tessellation::LineJoin,
        miter: f32,
    },
}

impl Scene {
    pub(crate) fn shapes(&self, color: Color32) -> Vec<Shape> {
        let mut vertices = self.vertices.clone();
        for vertex in &mut vertices {
            let alpha = vertex.color.a();
            vertex.color = Color32::from_rgba_unmultiplied(
                color.r(),
                color.g(),
                color.b(),
                ((alpha as u16 * color.a() as u16) / 255) as u8,
            );
        }
        let mesh = egui::Mesh {
            indices: self.indices.clone(),
            vertices,
            texture_id: egui::TextureId::default(),
        };
        vec![Shape::mesh(mesh)]
    }

    /// Serialize the scene as a standalone SVG document.
    ///
    /// Coordinates are egui points, which map one-to-one to SVG user units.
    /// The scene is monochrome, so `color` replaces all Typst fill colors and
    /// per-operation alpha is preserved.
    pub(crate) fn svg(&self, color: Color32) -> String {
        let width = self.size.x;
        let height = self.size.y;
        let mut out = String::new();
        let _ = write!(
            out,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.3}" height="{height:.3}" viewBox="0 0 {width:.3} {height:.3}">"#
        );

        let rgb = format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b());
        for op in &self.paths {
            let alpha = op.alpha.clamp(0.0, 1.0) * (color.a() as f32 / 255.0);
            if alpha <= 0.0 {
                continue;
            }
            match op.style {
                PathStyle::Fill(rule) => {
                    let rule = match rule {
                        lyon_tessellation::FillRule::NonZero => "nonzero",
                        lyon_tessellation::FillRule::EvenOdd => "evenodd",
                    };
                    out.push_str("<path d=\"");
                    write_path_data(&mut out, &op.path, self.offset);
                    let _ = write!(
                        out,
                        r#"" fill="{rgb}" fill-opacity="{alpha:.3}" fill-rule="{rule}"/>"#
                    );
                }
                PathStyle::Stroke {
                    width,
                    cap,
                    join,
                    miter,
                } => {
                    let cap = match cap {
                        lyon_tessellation::LineCap::Butt => "butt",
                        lyon_tessellation::LineCap::Round => "round",
                        lyon_tessellation::LineCap::Square => "square",
                    };
                    let join = match join {
                        lyon_tessellation::LineJoin::Miter => "miter",
                        lyon_tessellation::LineJoin::MiterClip => "miter-clip",
                        lyon_tessellation::LineJoin::Round => "round",
                        lyon_tessellation::LineJoin::Bevel => "bevel",
                    };
                    out.push_str("<path d=\"");
                    write_path_data(&mut out, &op.path, self.offset);
                    let _ = write!(
                        out,
                        r#"" fill="none" stroke="{rgb}" stroke-opacity="{alpha:.3}" stroke-width="{width:.3}" stroke-linecap="{cap}" stroke-linejoin="{join}" stroke-miterlimit="{miter:.3}"/>"#
                    );
                }
            }
        }

        out.push_str("</svg>");
        out
    }

    /// Approximate heap usage, used by the renderer's LRU cache.
    pub(crate) fn byte_size(&self) -> usize {
        let path_bytes = self
            .paths
            .iter()
            .map(|op| 32 + op.path.iter().count() * std::mem::size_of::<f32>() * 3)
            .sum::<usize>();
        self.vertices.len() * std::mem::size_of::<egui::epaint::Vertex>()
            + self.indices.len() * std::mem::size_of::<u32>()
            + path_bytes
    }
}

fn write_path_data(out: &mut String, path: &lyon_tessellation::path::Path, offset: Vec2) {
    for event in path.iter() {
        match event {
            lyon_tessellation::path::Event::Begin { at } => {
                let _ = write!(out, "M{:.3} {:.3}", at.x + offset.x, at.y + offset.y);
            }
            lyon_tessellation::path::Event::Line { to, .. } => {
                let _ = write!(out, "L{:.3} {:.3}", to.x + offset.x, to.y + offset.y);
            }
            lyon_tessellation::path::Event::Quadratic { ctrl, to, .. } => {
                let _ = write!(
                    out,
                    "Q{:.3} {:.3} {:.3} {:.3}",
                    ctrl.x + offset.x,
                    ctrl.y + offset.y,
                    to.x + offset.x,
                    to.y + offset.y
                );
            }
            lyon_tessellation::path::Event::Cubic {
                ctrl1, ctrl2, to, ..
            } => {
                let _ = write!(
                    out,
                    "C{:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
                    ctrl1.x + offset.x,
                    ctrl1.y + offset.y,
                    ctrl2.x + offset.x,
                    ctrl2.y + offset.y,
                    to.x + offset.x,
                    to.y + offset.y
                );
            }
            lyon_tessellation::path::Event::End { close: true, .. } => out.push('Z'),
            lyon_tessellation::path::Event::End { close: false, .. } => {}
        }
    }
}

/// Convert Typst's SVG output into a color-independent egui scene.
///
/// `scale` converts SVG pixels (96 DPI) to egui points; Typst sizes are in
/// points, so callers use `0.75`. `baseline` is the Typst frame baseline in
/// points, measured from the top of the page.
#[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
pub(crate) fn svg_to_scene(svg: &str, scale: f32, baseline: f32) -> Result<Scene, Error> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default())
        .map_err(|error| Error::Svg(error.to_string()))?;
    let page = Vec2::new(tree.size().width() * scale, tree.size().height() * scale);
    let mut scene = SceneBuilder::new();
    for node in tree.root().children() {
        walk(node, 1.0, page, scale, &mut scene)?;
    }
    scene.finish(baseline)
}

#[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
fn walk(
    node: &usvg::Node,
    opacity: f32,
    page: Vec2,
    scale: f32,
    scene: &mut SceneBuilder,
) -> Result<(), Error> {
    if scene.too_complex {
        return Ok(());
    }

    match node {
        usvg::Node::Group(group) => {
            if group.clip_path().is_some() {
                return Err(Error::Unsupported("clip path".to_string()));
            }
            if group.mask().is_some() {
                return Err(Error::Unsupported("mask".to_string()));
            }
            if !group.filters().is_empty() {
                return Err(Error::Unsupported("filter".to_string()));
            }

            let opacity = opacity * group.opacity().get();
            for child in group.children() {
                walk(child, opacity, page, scale, scene)?;
            }
        }
        usvg::Node::Path(path) => {
            if !path.is_visible() {
                return Ok(());
            }
            let transform = path.abs_transform();
            let Some(data) = path.data().clone().transform(scaled(transform, scale)) else {
                return Ok(());
            };
            let bounds = data.bounds();
            let fill = path.fill();
            let stroke = path.stroke();

            // Typst's auto-sized page includes a full-page background rectangle.
            if fill.is_some()
                && stroke.is_none()
                && bounds.width() >= page.x * 0.995
                && bounds.height() >= page.y * 0.995
            {
                return Ok(());
            }

            if let Some(fill) = fill {
                check_paint(fill.paint(), "fill")?;
                let rule = match fill.rule() {
                    usvg::FillRule::NonZero => lyon_tessellation::FillRule::NonZero,
                    usvg::FillRule::EvenOdd => lyon_tessellation::FillRule::EvenOdd,
                };
                scene.fill(&data, rule, fill.opacity().get() * opacity);
            }

            if let Some(stroke) = stroke {
                check_paint(stroke.paint(), "stroke")?;
                let sx = (transform.sx * transform.sx + transform.ky * transform.ky).sqrt();
                let sy = (transform.kx * transform.kx + transform.sy * transform.sy).sqrt();
                let width = stroke.width().get() * scale * (sx + sy) * 0.5;
                scene.stroke(
                    &data,
                    width,
                    stroke.opacity().get() * opacity,
                    stroke.linecap(),
                    stroke.linejoin(),
                    stroke.miterlimit().get(),
                );
            }
        }
        // Typst's SVG output outlines text into paths. If a future version
        // emits text or image nodes, reject the render rather than silently
        // producing an incomplete preview.
        usvg::Node::Text(_) => {
            return Err(Error::Unsupported("text node".to_string()));
        }
        usvg::Node::Image(_) => {
            return Err(Error::Unsupported("image node".to_string()));
        }
    }
    Ok(())
}

#[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
fn check_paint(paint: &usvg::Paint, role: &str) -> Result<(), Error> {
    match paint {
        usvg::Paint::Color(_) => Ok(()),
        usvg::Paint::LinearGradient(_) | usvg::Paint::RadialGradient(_) => {
            Err(Error::Unsupported(format!("{role} gradient")))
        }
        usvg::Paint::Pattern(_) => Err(Error::Unsupported(format!("{role} pattern"))),
    }
}

#[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
fn scaled(transform: Transform, scale: f32) -> Transform {
    Transform {
        sx: transform.sx * scale,
        ky: transform.ky * scale,
        kx: transform.kx * scale,
        sy: transform.sy * scale,
        tx: transform.tx * scale,
        ty: transform.ty * scale,
    }
}

pub(crate) struct SceneBuilder {
    vertices: Vec<egui::epaint::Vertex>,
    indices: Vec<u32>,
    paths: Vec<PathOp>,
    too_complex: bool,
}

impl SceneBuilder {
    pub(crate) fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
            paths: Vec::new(),
            too_complex: false,
        }
    }

    #[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
    fn fill(&mut self, path: &SkPath, rule: lyon_tessellation::FillRule, alpha: f32) {
        let Some(path) = to_lyon(path) else {
            return;
        };
        self.fill_path(&path, rule, alpha);
    }

    pub(crate) fn fill_path(
        &mut self,
        path: &lyon_tessellation::path::Path,
        rule: lyon_tessellation::FillRule,
        alpha: f32,
    ) {
        if !self.too_complex {
            self.paths.push(PathOp {
                path: path.clone(),
                style: PathStyle::Fill(rule),
                alpha,
            });
        }
        let mut buffers = VertexBuffers::<Pos2, u32>::new();
        let mut tessellator = FillTessellator::new();
        let options = FillOptions::default()
            .with_fill_rule(rule)
            .with_tolerance(TESSELLATION_TOLERANCE);
        let built = tessellator.tessellate_path(
            path,
            &options,
            &mut BuffersBuilder::new(&mut buffers, |vertex: lyon_tessellation::FillVertex| {
                Pos2::new(vertex.position().x, vertex.position().y)
            }),
        );
        if built.is_ok() {
            self.append(buffers, alpha);
        }
    }

    #[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
    fn stroke(
        &mut self,
        path: &SkPath,
        width: f32,
        alpha: f32,
        cap: usvg::LineCap,
        join: usvg::LineJoin,
        miter: f32,
    ) {
        let Some(path) = to_lyon(path) else {
            return;
        };
        let cap = match cap {
            usvg::LineCap::Butt => lyon_tessellation::LineCap::Butt,
            usvg::LineCap::Round => lyon_tessellation::LineCap::Round,
            usvg::LineCap::Square => lyon_tessellation::LineCap::Square,
        };
        let join = match join {
            usvg::LineJoin::Miter => lyon_tessellation::LineJoin::Miter,
            usvg::LineJoin::MiterClip => lyon_tessellation::LineJoin::MiterClip,
            usvg::LineJoin::Round => lyon_tessellation::LineJoin::Round,
            usvg::LineJoin::Bevel => lyon_tessellation::LineJoin::Bevel,
        };
        self.stroke_path(&path, width, alpha, cap, join, miter);
    }

    pub(crate) fn stroke_path(
        &mut self,
        path: &lyon_tessellation::path::Path,
        width: f32,
        alpha: f32,
        cap: lyon_tessellation::LineCap,
        join: lyon_tessellation::LineJoin,
        miter: f32,
    ) {
        if !self.too_complex {
            self.paths.push(PathOp {
                path: path.clone(),
                style: PathStyle::Stroke {
                    width: width.max(0.1),
                    cap,
                    join,
                    miter: miter.max(1.0),
                },
                alpha,
            });
        }
        let mut buffers = VertexBuffers::<Pos2, u32>::new();
        let mut tessellator = StrokeTessellator::new();
        let options = StrokeOptions::default()
            .with_tolerance(TESSELLATION_TOLERANCE)
            .with_line_width(width.max(0.1))
            .with_line_cap(cap)
            .with_line_join(join)
            .with_miter_limit(miter.max(1.0));
        let built = tessellator.tessellate_path(
            path,
            &options,
            &mut BuffersBuilder::new(&mut buffers, |vertex: lyon_tessellation::StrokeVertex| {
                Pos2::new(vertex.position().x, vertex.position().y)
            }),
        );
        if built.is_ok() {
            self.append(buffers, alpha);
        }
    }

    fn append(&mut self, buffers: VertexBuffers<Pos2, u32>, alpha: f32) {
        if self.too_complex {
            return;
        }
        if self.vertices.len().saturating_add(buffers.vertices.len()) > MAX_VERTICES {
            self.too_complex = true;
            return;
        }

        let base = self.vertices.len() as u32;
        let alpha = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        self.vertices.extend(
            buffers
                .vertices
                .into_iter()
                .map(|pos| egui::epaint::Vertex {
                    pos,
                    uv: egui::epaint::WHITE_UV,
                    color: Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
                }),
        );
        self.indices
            .extend(buffers.indices.into_iter().map(|index| index + base));
    }

    pub(crate) fn finish(mut self, baseline: f32) -> Result<Scene, Error> {
        if self.too_complex {
            return Err(Error::TooComplex {
                vertices: MAX_VERTICES + 1,
                max: MAX_VERTICES,
            });
        }
        if self.vertices.is_empty() || self.indices.is_empty() {
            return Err(Error::Empty);
        }
        let mut min = Pos2::new(f32::INFINITY, f32::INFINITY);
        let mut max = Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
        for vertex in &self.vertices {
            min.x = min.x.min(vertex.pos.x);
            min.y = min.y.min(vertex.pos.y);
            max.x = max.x.max(vertex.pos.x);
            max.y = max.y.max(vertex.pos.y);
        }
        if !min.is_finite() || !max.is_finite() || !baseline.is_finite() {
            return Err(Error::Svg(
                "the SVG produced non-finite geometry".to_string(),
            ));
        }

        let offset = Vec2::new(-min.x + PADDING, -min.y + PADDING);
        for vertex in &mut self.vertices {
            vertex.pos += offset;
        }
        let size = Vec2::new(max.x - min.x + PADDING * 2.0, max.y - min.y + PADDING * 2.0);
        if size.x <= 0.0 || size.y <= 0.0 {
            return Err(Error::Empty);
        }

        // Keep the baseline inside the measured box even if Typst reports a
        // baseline slightly outside the ink bounds.
        let baseline = (baseline + offset.y).clamp(0.0, size.y);
        Ok(Scene {
            vertices: self.vertices,
            indices: self.indices,
            paths: std::mem::take(&mut self.paths),
            offset,
            size,
            baseline,
        })
    }
}

#[cfg(all(feature = "svg-backend", any(test, not(feature = "frame-backend"))))]
fn to_lyon(path: &SkPath) -> Option<lyon_tessellation::path::Path> {
    let mut builder = lyon_tessellation::path::Path::builder();
    let mut open = false;
    for segment in path.segments() {
        match segment {
            tiny_skia_path::PathSegment::MoveTo(point) => {
                if open {
                    builder.end(false);
                }
                builder.begin(lyon_tessellation::math::point(point.x, point.y));
                open = true;
            }
            tiny_skia_path::PathSegment::LineTo(point) => {
                if open {
                    builder.line_to(lyon_tessellation::math::point(point.x, point.y));
                }
            }
            tiny_skia_path::PathSegment::QuadTo(control, point) => {
                if open {
                    builder.quadratic_bezier_to(
                        lyon_tessellation::math::point(control.x, control.y),
                        lyon_tessellation::math::point(point.x, point.y),
                    );
                }
            }
            tiny_skia_path::PathSegment::CubicTo(a, b, point) => {
                if open {
                    builder.cubic_bezier_to(
                        lyon_tessellation::math::point(a.x, a.y),
                        lyon_tessellation::math::point(b.x, b.y),
                        lyon_tessellation::math::point(point.x, point.y),
                    );
                }
            }
            tiny_skia_path::PathSegment::Close => {
                if open {
                    builder.end(true);
                    open = false;
                }
            }
        }
    }
    if open {
        builder.end(false);
    }
    Some(builder.build())
}

#[cfg(all(test, feature = "svg-backend"))]
mod tests {
    use super::*;

    fn svg(body: &str) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100">{body}</svg>"#
        )
    }

    #[test]
    fn rejects_clip_paths() {
        let source = svg(
            r#"<defs><clipPath id="c"><rect width="50" height="50"/></clipPath></defs>
               <g clip-path="url(#c)"><rect width="100" height="100"/></g>"#,
        );
        assert!(matches!(
            svg_to_scene(&source, 0.75, 0.0),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn rejects_gradients() {
        let source = svg(
            r#"<defs><linearGradient id="g"><stop offset="0" stop-color="red"/>
               <stop offset="1" stop-color="blue"/></linearGradient></defs>
               <rect width="40" height="40" fill="url(#g)"/>"#,
        );
        assert!(matches!(
            svg_to_scene(&source, 0.75, 0.0),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn rejects_masks() {
        let source = svg(
            r#"<defs><mask id="m"><rect width="50" height="50" fill="white"/></mask></defs>
               <g mask="url(#m)"><rect width="100" height="100"/></g>"#,
        );
        assert!(matches!(
            svg_to_scene(&source, 0.75, 0.0),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn empty_svg_is_empty_geometry() {
        let source = svg("");
        assert!(matches!(
            svg_to_scene(&source, 0.75, 0.0),
            Err(Error::Empty)
        ));
    }

    #[test]
    fn solid_rect_produces_finite_geometry() {
        let source = svg(r#"<rect x="20" y="30" width="40" height="20" fill="black"/>"#);
        let scene = svg_to_scene(&source, 0.75, 25.0).expect("scene");
        assert!(scene.size.x > 0.0 && scene.size.y > 0.0);
        assert!(scene.baseline.is_finite());
        assert!(scene.baseline >= 0.0 && scene.baseline <= scene.size.y);
    }
}
