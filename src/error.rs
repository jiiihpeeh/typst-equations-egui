use thiserror::Error;

/// Errors returned by the renderer.
#[derive(Debug, Error)]
pub enum Error {
    /// Typst rejected the math source or failed to lay it out.
    #[error("Typst compilation failed: {0}")]
    Compile(String),

    /// The generated SVG could not be parsed or converted.
    #[error("SVG conversion failed: {0}")]
    Svg(String),

    /// The formula compiled, but produced no drawable geometry.
    #[error("the renderer produced no geometry")]
    Empty,

    /// The supplied font data could not be loaded.
    #[error("font error: {0}")]
    Font(String),

    /// The SVG uses a feature this renderer does not implement yet.
    #[error("unsupported SVG feature: {0}")]
    Unsupported(String),

    /// The equation source exceeds the safety limit.
    #[error("equation source is too long: {len} bytes (limit {max})")]
    SourceTooLong {
        /// Actual source length in bytes.
        len: usize,
        /// Maximum accepted source length in bytes.
        max: usize,
    },

    /// The equation source nests brackets more deeply than the safety limit.
    #[error("equation source nests brackets too deeply: {depth} levels (limit {max})")]
    SourceTooDeep {
        /// Deepest nesting level encountered.
        depth: usize,
        /// Maximum accepted nesting level.
        max: usize,
    },

    /// Tessellation produced more geometry than the safety limit allows.
    #[error("the formula is too complex: {vertices} vertices (limit {max})")]
    TooComplex {
        /// Vertex count reported when the limit was hit.
        vertices: usize,
        /// Maximum accepted vertex count.
        max: usize,
    },

    /// The render options are not usable.
    #[error("invalid render options: {0}")]
    Options(String),

    /// Raster image export failed.
    #[error("image export failed: {0}")]
    Image(String),

    /// Typst panicked internally while rendering. This is caught at the API
    /// boundary and reported instead of unwinding into the caller.
    #[error("the renderer panicked: {0}")]
    Panic(String),
}
