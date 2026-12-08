use thiserror::Error;

/// Errors returned by the renderer.
#[derive(Debug, Error)]
pub enum Error {
    #[error("Typst compilation failed: {0}")]
    Compile(String),
    #[error("SVG conversion failed: {0}")]
    Svg(String),
    #[error("the renderer produced no geometry")]
    Empty,
    #[error("font error: {0}")]
    Font(String),
    #[error("unsupported SVG feature: {0}")]
    Unsupported(String),
}
