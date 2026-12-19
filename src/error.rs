use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    /// The input is not JSON, or has missing, unknown or mistyped keys.
    #[error("{error}")]
    Json {
        error: serde_json::Error,
        #[source_code]
        text: Arc<NamedSource<String>>,
        #[label("here")]
        span: SourceSpan,
    },
    /// The JSON is well-formed but inconsistent.
    #[error("{0}")]
    Invalid(String),
    #[error("the generated SVG could not be read")]
    Svg(#[from] resvg::usvg::Error),
    #[error(
        "cannot create a {width}x{height} px image (each side must be 1 to 16384 px); adjust --scale"
    )]
    ImageSize { width: f32, height: f32 },
    #[error("cannot encode the PNG: {0}")]
    Encode(String),
}

impl Error {
    pub(crate) fn json(error: serde_json::Error, name: &str, text: &str) -> Self {
        let before = text.split_inclusive('\n').take(error.line().saturating_sub(1));
        let line_start: usize = before.map(str::len).sum();
        let at = (line_start + error.column().saturating_sub(1)).min(text.len());
        let text = Arc::new(NamedSource::new(name, text.to_owned()));
        Self::Json { error, text, span: at.into() }
    }
}
