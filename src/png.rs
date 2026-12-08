//! Raster PNG export for a tessellated [`Scene`].
//!
//! The scene is already a triangle mesh, so export uses a small software
//! rasterizer with 4×4 supersampling. This keeps PNG support independent of
//! the optional SVG backend and avoids pulling in a GPU or image stack.

use std::sync::OnceLock;

use egui::Color32;

use crate::error::Error;
use crate::svg::Scene;

/// Supersampling factor per axis. `4` means 16 samples per output pixel.
const SUPERSAMPLE: u32 = 4;

/// Largest accepted output dimension per axis.
const MAX_DIMENSION: u32 = 16_384;

/// Largest accepted output image, in pixels. Keeps export memory bounded.
const MAX_PIXELS: u64 = 16_777_216;

/// Options for [`crate::TypstRenderer::render_png`].
#[derive(Clone, Debug)]
pub struct PngOptions {
    /// Pixels per egui point. `1.0` maps one point to one pixel; use `2.0` or
    /// higher for crisp HiDPI exports.
    pub scale: f32,
    /// Background color. `None` leaves the background transparent.
    pub background: Option<Color32>,
}

impl Default for PngOptions {
    fn default() -> Self {
        Self {
            scale: 1.0,
            background: None,
        }
    }
}

/// A PNG image produced by [`crate::TypstRenderer::render_png`].
#[derive(Clone, Debug)]
pub struct PngImage {
    /// Encoded PNG file bytes.
    pub data: Vec<u8>,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
}

impl Scene {
    pub(crate) fn png(&self, color: Color32, options: &PngOptions) -> Result<PngImage, Error> {
        if !options.scale.is_finite() || options.scale <= 0.0 {
            return Err(Error::Options(format!(
                "png scale must be positive and finite, got {}",
                options.scale
            )));
        }

        let width_f = (self.size.x * options.scale).ceil();
        let height_f = (self.size.y * options.scale).ceil();
        if !width_f.is_finite() || !height_f.is_finite() || width_f <= 0.0 || height_f <= 0.0 {
            return Err(Error::Image("invalid output dimensions".to_string()));
        }
        if width_f > MAX_DIMENSION as f32 || height_f > MAX_DIMENSION as f32 {
            return Err(Error::Image(format!(
                "output is too large: {width_f}×{height_f} px (limit {MAX_DIMENSION} px per side)"
            )));
        }

        let width = width_f as u32;
        let height = height_f as u32;
        if u64::from(width) * u64::from(height) > MAX_PIXELS {
            return Err(Error::Image(format!(
                "output is too large: {width}×{height} px (limit {MAX_PIXELS} pixels)"
            )));
        }

        let mut coverage = vec![0.0f32; width as usize * height as usize];
        rasterize(self, options.scale, width, height, &mut coverage);
        let rgba = composite(&coverage, color, options.background);
        let data = encode_png(width, height, &rgba);

        Ok(PngImage {
            data,
            width,
            height,
        })
    }
}

fn rasterize(scene: &Scene, scale: f32, width: u32, height: u32, coverage: &mut [f32]) {
    let inv_samples = 1.0 / (SUPERSAMPLE * SUPERSAMPLE) as f32;
    let vertices = &scene.vertices;

    for triangle in scene.indices.as_chunks::<3>().0 {
        let v0 = &vertices[triangle[0] as usize];
        let v1 = &vertices[triangle[1] as usize];
        let v2 = &vertices[triangle[2] as usize];

        let mut points = [
            (v0.pos.x * scale, v0.pos.y * scale),
            (v1.pos.x * scale, v1.pos.y * scale),
            (v2.pos.x * scale, v2.pos.y * scale),
        ];

        let area = cross(points[0], points[1], points[2]);
        if !area.is_finite() || area == 0.0 {
            continue;
        }
        if area < 0.0 {
            points.swap(1, 2);
        }

        let alpha = (f32::from(v0.color.a()) + f32::from(v1.color.a()) + f32::from(v2.color.a()))
            / (3.0 * 255.0);
        if alpha <= 0.0 {
            continue;
        }

        let min_x = points
            .iter()
            .map(|point| point.0)
            .fold(f32::INFINITY, f32::min)
            .floor()
            .max(0.0);
        let min_y = points
            .iter()
            .map(|point| point.1)
            .fold(f32::INFINITY, f32::min)
            .floor()
            .max(0.0);
        let max_x = points
            .iter()
            .map(|point| point.0)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .min(width as f32);
        let max_y = points
            .iter()
            .map(|point| point.1)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .min(height as f32);

        if max_x <= min_x || max_y <= min_y {
            continue;
        }

        for py in min_y as u32..max_y as u32 {
            let y = py as f32;
            for px in min_x as u32..max_x as u32 {
                let x = px as f32;
                let index = py as usize * width as usize + px as usize;

                // A convex triangle that contains all four pixel corners
                // contains the whole pixel, so skip the sample loop.
                if inside(points, x, y)
                    && inside(points, x + 1.0, y)
                    && inside(points, x, y + 1.0)
                    && inside(points, x + 1.0, y + 1.0)
                {
                    coverage[index] += alpha;
                    continue;
                }

                let mut count = 0u32;
                for sy in 0..SUPERSAMPLE {
                    let sample_y = y + (sy as f32 + 0.5) / SUPERSAMPLE as f32;
                    for sx in 0..SUPERSAMPLE {
                        let sample_x = x + (sx as f32 + 0.5) / SUPERSAMPLE as f32;
                        if inside(points, sample_x, sample_y) {
                            count += 1;
                        }
                    }
                }

                if count > 0 {
                    coverage[index] += alpha * count as f32 * inv_samples;
                }
            }
        }
    }
}

#[inline]
fn cross(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

#[inline]
fn inside(points: [(f32, f32); 3], x: f32, y: f32) -> bool {
    cross(points[1], points[2], (x, y)) >= 0.0
        && cross(points[2], points[0], (x, y)) >= 0.0
        && cross(points[0], points[1], (x, y)) >= 0.0
}

fn composite(coverage: &[f32], color: Color32, background: Option<Color32>) -> Vec<u8> {
    let text_alpha = f32::from(color.a()) / 255.0;
    let (bg_r, bg_g, bg_b, bg_a) = match background {
        Some(background) => (
            f32::from(background.r()),
            f32::from(background.g()),
            f32::from(background.b()),
            f32::from(background.a()) / 255.0,
        ),
        None => (0.0, 0.0, 0.0, 0.0),
    };

    let mut rgba = Vec::with_capacity(coverage.len() * 4);
    for &coverage in coverage {
        let alpha = coverage.clamp(0.0, 1.0) * text_alpha;
        let out_alpha = alpha + bg_a * (1.0 - alpha);
        let (r, g, b) = if out_alpha > 0.0 {
            (
                (f32::from(color.r()) * alpha + bg_r * bg_a * (1.0 - alpha)) / out_alpha,
                (f32::from(color.g()) * alpha + bg_g * bg_a * (1.0 - alpha)) / out_alpha,
                (f32::from(color.b()) * alpha + bg_b * bg_a * (1.0 - alpha)) / out_alpha,
            )
        } else {
            (0.0, 0.0, 0.0)
        };

        rgba.push(round_channel(r));
        rgba.push(round_channel(g));
        rgba.push(round_channel(b));
        rgba.push(round_channel(out_alpha * 255.0));
    }
    rgba
}

#[inline]
fn round_channel(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let stride = width as usize * 4;
    let mut filtered = Vec::with_capacity((stride + 1) * height as usize);
    for row in rgba.chunks_exact(stride) {
        // Filter type 0 (None). The deflate pass still compresses the result.
        filtered.push(0);
        filtered.extend_from_slice(row);
    }
    let compressed = fdeflate::compress_to_vec(&filtered);

    let mut out = Vec::with_capacity(compressed.len() + 64);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // RGBA
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter method
    ihdr[12] = 0; // no interlace
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"IDAT", &compressed);
    write_chunk(&mut out, b"IEND", &[]);
    out
}

fn write_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);

    let mut crc = crc32_update(0xFFFF_FFFF, kind);
    crc = crc32_update(crc, data);
    out.extend_from_slice(&(crc ^ 0xFFFF_FFFF).to_be_bytes());
}

fn crc32_update(mut crc: u32, data: &[u8]) -> u32 {
    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut table = [0u32; 256];
        for (index, entry) in table.iter_mut().enumerate() {
            let mut value = index as u32;
            for _ in 0..8 {
                value = if value & 1 != 0 {
                    0xEDB8_8320 ^ (value >> 1)
                } else {
                    value >> 1
                };
            }
            *entry = value;
        }
        table
    });

    for &byte in data {
        crc = table[((crc ^ u32::from(byte)) & 0xff) as usize] ^ (crc >> 8);
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_known_value() {
        // CRC-32 of "123456789".
        assert_eq!(
            crc32_update(0xFFFF_FFFF, b"123456789") ^ 0xFFFF_FFFF,
            0xCBF4_3926
        );
    }
}
