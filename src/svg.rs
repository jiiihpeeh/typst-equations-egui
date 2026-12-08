use egui::{Color32, Pos2, Shape, Vec2};
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillTessellator, StrokeOptions, StrokeTessellator, VertexBuffers,
};
use tiny_skia_path::{Path as SkPath, Transform};

use crate::error::Error;

/// A color-independent vector scene. Text color is applied when a `Shape` is
/// produced, so changing themes does not require recompiling Typst.
#[derive(Clone)]
pub(crate) struct Scene {
    vertices: Vec<egui::epaint::Vertex>,
    indices: Vec<u32>,
    pub(crate) size: Vec2,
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
}

pub(crate) fn svg_to_scene(svg: &str, scale: f32) -> Result<Scene, Error> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default())
        .map_err(|error| Error::Svg(error.to_string()))?;
    let page = Vec2::new(tree.size().width() * scale, tree.size().height() * scale);
    let mut scene = SceneBuilder::new();
    for node in tree.root().children() {
        walk(node, 1.0, page, scale, &mut scene);
    }
    scene.finish()
}

fn walk(node: &usvg::Node, opacity: f32, page: Vec2, scale: f32, scene: &mut SceneBuilder) {
    match node {
        usvg::Node::Group(group) => {
            let opacity = opacity * group.opacity().get();
            // Clip paths, masks and filters are intentionally not implemented
            // in 0.1. Typst math produced by this crate does not use them.
            for child in group.children() {
                walk(child, opacity, page, scale, scene);
            }
        }
        usvg::Node::Path(path) => {
            if !path.is_visible() {
                return;
            }
            let transform = path.abs_transform();
            let Some(data) = path.data().clone().transform(scaled(transform, scale)) else {
                return;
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
                return;
            }

            if let Some(fill) = fill {
                let rule = match fill.rule() {
                    usvg::FillRule::NonZero => lyon_tessellation::FillRule::NonZero,
                    usvg::FillRule::EvenOdd => lyon_tessellation::FillRule::EvenOdd,
                };
                scene.fill(&data, rule, fill.opacity().get() * opacity);
            }

            if let Some(stroke) = stroke {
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
        // emits a text or image node, skip it rather than silently producing
        // a broken preview.
        usvg::Node::Text(_) | usvg::Node::Image(_) => {}
    }
}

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

struct SceneBuilder {
    vertices: Vec<egui::epaint::Vertex>,
    indices: Vec<u32>,
}

impl SceneBuilder {
    fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    fn fill(&mut self, path: &SkPath, rule: lyon_tessellation::FillRule, alpha: f32) {
        let Some(path) = to_lyon(path) else {
            return;
        };
        let mut buffers = VertexBuffers::<Pos2, u32>::new();
        let mut tessellator = FillTessellator::new();
        let options = FillOptions::default().with_fill_rule(rule);
        let built = tessellator.tessellate_path(
            &path,
            &options,
            &mut BuffersBuilder::new(&mut buffers, |vertex: lyon_tessellation::FillVertex| {
                Pos2::new(vertex.position().x, vertex.position().y)
            }),
        );
        if built.is_ok() {
            self.append(buffers, alpha);
        }
    }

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
        let mut buffers = VertexBuffers::<Pos2, u32>::new();
        let mut tessellator = StrokeTessellator::new();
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
        let options = StrokeOptions::default()
            .with_line_width(width.max(0.1))
            .with_line_cap(cap)
            .with_line_join(join)
            .with_miter_limit(miter.max(1.0));
        let built = tessellator.tessellate_path(
            &path,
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

    fn finish(mut self) -> Result<Scene, Error> {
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
        let padding = 2.0;
        let offset = Vec2::new(-min.x + padding, -min.y + padding);
        for vertex in &mut self.vertices {
            vertex.pos += offset;
        }
        let size = Vec2::new(max.x - min.x + padding * 2.0, max.y - min.y + padding * 2.0);
        Ok(Scene {
            vertices: self.vertices,
            indices: self.indices,
            size,
        })
    }
}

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
