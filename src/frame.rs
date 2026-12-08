//! Direct conversion from Typst frames to egui meshes.
//!
//! This avoids serializing to SVG and parsing it again. It is the minimal-build
//! rendering path; the SVG backend remains available for comparison and as an
//! escape hatch.

use typst_library::layout::{Abs, Frame, FrameItem, GroupItem, Point, Ratio, Transform};
use typst_library::text::TextItem;
use typst_library::visualize::{CurveItem, FillRule, Geometry, LineCap, LineJoin, Paint, Shape};

use crate::error::Error;
use crate::svg::{Scene, SceneBuilder};

/// Convert a Typst page frame into a color-independent scene.
pub(crate) fn frame_to_scene(frame: &Frame, baseline: f32) -> Result<Scene, Error> {
    let mut builder = SceneBuilder::new();
    walk_frame(frame, Transform::identity(), &mut builder)?;
    builder.finish(baseline)
}

fn walk_frame(frame: &Frame, state: Transform, builder: &mut SceneBuilder) -> Result<(), Error> {
    for (pos, item) in frame.items() {
        let state = state.pre_concat(Transform::translate(pos.x, pos.y));
        match item {
            FrameItem::Group(group) => walk_group(group, state, builder)?,
            FrameItem::Text(text) => walk_text(text, state, builder)?,
            FrameItem::Shape(shape, _) => walk_shape(shape, state, builder)?,
            FrameItem::Image(..) => {
                return Err(Error::Unsupported("image".to_string()));
            }
            FrameItem::Link(..) | FrameItem::Tag(_) => {}
        }
    }
    Ok(())
}

fn walk_group(
    group: &GroupItem,
    state: Transform,
    builder: &mut SceneBuilder,
) -> Result<(), Error> {
    if group.clip.is_some() {
        return Err(Error::Unsupported("clip path".to_string()));
    }
    let state = state.pre_concat(group.transform);
    walk_frame(&group.frame, state, builder)
}

fn walk_shape(shape: &Shape, state: Transform, builder: &mut SceneBuilder) -> Result<(), Error> {
    let Some(path) = geometry_path(&shape.geometry, state) else {
        return Ok(());
    };

    if let Some(fill) = &shape.fill {
        let alpha = paint_alpha(fill)?;
        if alpha > 0.0 {
            let rule = match shape.fill_rule {
                FillRule::NonZero => lyon_tessellation::FillRule::NonZero,
                FillRule::EvenOdd => lyon_tessellation::FillRule::EvenOdd,
            };
            builder.fill_path(&path, rule, alpha);
        }
    }

    if let Some(stroke) = &shape.stroke {
        let alpha = paint_alpha(&stroke.paint)?;
        if alpha > 0.0 {
            let width = stroke.thickness.to_pt() as f32 * average_scale(state);
            builder.stroke_path(
                &path,
                width,
                alpha,
                map_cap(stroke.cap),
                map_join(stroke.join),
                stroke.miter_limit.get() as f32,
            );
        }
    }

    Ok(())
}

fn walk_text(text: &TextItem, state: Transform, builder: &mut SceneBuilder) -> Result<(), Error> {
    let fill_alpha = paint_alpha(&text.fill)?;
    let stroke_alpha = text
        .stroke
        .as_ref()
        .map(|stroke| paint_alpha(&stroke.paint))
        .transpose()?;

    let font_scale = text.size.to_pt() / text.font.units_per_em();
    let flip = Transform::scale(Ratio::one(), Ratio::new(-1.0));
    let mut x = 0.0f64;
    let mut y = 0.0f64;

    for glyph in &text.glyphs {
        let x_offset = x + glyph.x_offset.at(text.size).to_pt();
        let y_offset = y + glyph.y_offset.at(text.size).to_pt();

        let glyph_transform = state
            .pre_concat(flip)
            .pre_concat(Transform::translate(Abs::pt(x_offset), Abs::pt(y_offset)))
            .pre_concat(Transform::scale(
                Ratio::new(font_scale),
                Ratio::new(font_scale),
            ));

        let path = glyph_path(text, glyph.id, glyph_transform);
        if let Some(path) = path {
            if fill_alpha > 0.0 {
                builder.fill_path(&path, lyon_tessellation::FillRule::NonZero, fill_alpha);
            }
            if let (Some(stroke), Some(alpha)) = (&text.stroke, stroke_alpha) {
                let width = stroke.thickness.to_pt() as f32 * average_scale(state);
                builder.stroke_path(
                    &path,
                    width,
                    alpha,
                    map_cap(stroke.cap),
                    map_join(stroke.join),
                    stroke.miter_limit.get() as f32,
                );
            }
        }

        x += glyph.x_advance.at(text.size).to_pt();
        y += glyph.y_advance.at(text.size).to_pt();
    }

    Ok(())
}

fn paint_alpha(paint: &Paint) -> Result<f32, Error> {
    match paint {
        Paint::Solid(color) => Ok(color.alpha().unwrap_or(1.0)),
        Paint::Gradient(_) => Err(Error::Unsupported("gradient paint".to_string())),
        Paint::Tiling(_) => Err(Error::Unsupported("tiling paint".to_string())),
    }
}

fn average_scale(transform: Transform) -> f32 {
    let sx = (transform.sx.get().powi(2) + transform.ky.get().powi(2)).sqrt();
    let sy = (transform.kx.get().powi(2) + transform.sy.get().powi(2)).sqrt();
    ((sx + sy) * 0.5) as f32
}

fn map_cap(cap: LineCap) -> lyon_tessellation::LineCap {
    match cap {
        LineCap::Butt => lyon_tessellation::LineCap::Butt,
        LineCap::Round => lyon_tessellation::LineCap::Round,
        LineCap::Square => lyon_tessellation::LineCap::Square,
    }
}

fn map_join(join: LineJoin) -> lyon_tessellation::LineJoin {
    match join {
        LineJoin::Miter => lyon_tessellation::LineJoin::Miter,
        LineJoin::Round => lyon_tessellation::LineJoin::Round,
        LineJoin::Bevel => lyon_tessellation::LineJoin::Bevel,
    }
}

fn transform_point(transform: Transform, point: Point) -> Point {
    Point::new(
        transform.sx.of(point.x) + transform.kx.of(point.y) + transform.tx,
        transform.ky.of(point.x) + transform.sy.of(point.y) + transform.ty,
    )
}

fn lyon_point(transform: Transform, point: Point) -> lyon_tessellation::math::Point {
    let point = transform_point(transform, point);
    lyon_tessellation::math::point(point.x.to_pt() as f32, point.y.to_pt() as f32)
}

fn geometry_path(
    geometry: &Geometry,
    transform: Transform,
) -> Option<lyon_tessellation::path::Path> {
    let mut builder = lyon_tessellation::path::Path::builder();
    match geometry {
        Geometry::Line(to) => {
            builder.begin(lyon_point(transform, Point::zero()));
            builder.line_to(lyon_point(transform, *to));
            builder.end(false);
        }
        Geometry::Rect(size) => {
            let zero = Abs::zero();
            builder.begin(lyon_point(transform, Point::new(zero, zero)));
            builder.line_to(lyon_point(transform, Point::new(size.x, zero)));
            builder.line_to(lyon_point(transform, Point::new(size.x, size.y)));
            builder.line_to(lyon_point(transform, Point::new(zero, size.y)));
            builder.end(true);
        }
        Geometry::Curve(curve) => {
            let mut open = false;
            for item in &curve.0 {
                match item {
                    CurveItem::Move(point) => {
                        if open {
                            builder.end(false);
                        }
                        builder.begin(lyon_point(transform, *point));
                        open = true;
                    }
                    CurveItem::Line(point) => {
                        if open {
                            builder.line_to(lyon_point(transform, *point));
                        }
                    }
                    CurveItem::Cubic(a, b, point) => {
                        if open {
                            builder.cubic_bezier_to(
                                lyon_point(transform, *a),
                                lyon_point(transform, *b),
                                lyon_point(transform, *point),
                            );
                        }
                    }
                    CurveItem::Close => {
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
        }
    }
    Some(builder.build())
}

fn glyph_path(
    text: &TextItem,
    glyph_id: u16,
    transform: Transform,
) -> Option<lyon_tessellation::path::Path> {
    let mut builder = GlyphPathBuilder {
        builder: lyon_tessellation::path::Path::builder(),
        transform,
        open: false,
        any: false,
    };
    text.font
        .ttf()
        .outline_glyph(ttf_parser::GlyphId(glyph_id), &mut builder)?;
    builder.finish()
}

struct GlyphPathBuilder {
    builder: lyon_tessellation::path::Builder,
    transform: Transform,
    open: bool,
    any: bool,
}

impl GlyphPathBuilder {
    fn point(&self, x: f32, y: f32) -> lyon_tessellation::math::Point {
        let point = Point::new(Abs::pt(x as f64), Abs::pt(y as f64));
        lyon_point(self.transform, point)
    }

    fn finish(mut self) -> Option<lyon_tessellation::path::Path> {
        if self.open {
            self.builder.end(false);
        }
        if self.any {
            Some(self.builder.build())
        } else {
            None
        }
    }
}

impl ttf_parser::OutlineBuilder for GlyphPathBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.open {
            self.builder.end(false);
        }
        self.builder.begin(self.point(x, y));
        self.open = true;
        self.any = true;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        if self.open {
            self.builder.line_to(self.point(x, y));
        }
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        if self.open {
            self.builder
                .quadratic_bezier_to(self.point(x1, y1), self.point(x, y));
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        if self.open {
            self.builder
                .cubic_bezier_to(self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        }
    }

    fn close(&mut self) {
        if self.open {
            self.builder.end(true);
            self.open = false;
        }
    }
}

#[cfg(all(
    test,
    feature = "svg-backend",
    feature = "frame-backend",
    feature = "stix"
))]
mod tests {
    use egui::{Color32, Shape};

    use super::*;
    use crate::engine::Engine;
    use crate::svg::svg_to_scene;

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
        r##"#text(fill: rgb("#ff0000"))[red] + #text(fill: rgb("#0000ff"))[blue]"##,
    ];

    fn vertex_count(scene: &Scene) -> usize {
        scene
            .shapes(Color32::BLACK)
            .iter()
            .map(|shape| match shape {
                Shape::Mesh(mesh) => mesh.vertices.len(),
                _ => 0,
            })
            .sum()
    }

    #[test]
    fn frame_and_svg_backends_match_corpus() {
        let engine = Engine::new([include_bytes!("../assets/STIXTwoMath-Regular.otf").as_slice()])
            .expect("STIX");

        for math in FORMULAS {
            let (document, baseline) = engine.compile(math, 24.0, true).expect("compile");
            let page = document.pages().first().expect("page");

            let frame = frame_to_scene(&page.frame, baseline).expect("frame scene");
            let svg = engine.svg(math, 24.0, true).expect("svg");
            let svg = svg_to_scene(&svg.svg, 0.75, svg.baseline).expect("svg scene");

            assert!(
                (frame.size.x - svg.size.x).abs() < 0.05,
                "{math}: width {} vs {}",
                frame.size.x,
                svg.size.x
            );
            assert!(
                (frame.size.y - svg.size.y).abs() < 0.05,
                "{math}: height {} vs {}",
                frame.size.y,
                svg.size.y
            );
            assert!(
                (frame.baseline - svg.baseline).abs() < 0.05,
                "{math}: baseline {} vs {}",
                frame.baseline,
                svg.baseline
            );

            let frame_vertices = vertex_count(&frame);
            let svg_vertices = vertex_count(&svg);
            assert_eq!(
                frame_vertices, svg_vertices,
                "{math}: vertex count {frame_vertices} vs {svg_vertices}"
            );
        }
    }
}
