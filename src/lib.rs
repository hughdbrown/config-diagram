//! Renders a JSON description of devices and their connections to PNG.
//!
//! ```
//! let json = r#"{ "connections": [{ "from": "laptop", "to": "dock", "type": "usbc" }] }"#;
//! let png = netdiagram::render_str(json, &netdiagram::Options::default())?;
//! assert!(png.starts_with(b"\x89PNG"));
//! # Ok::<(), netdiagram::Error>(())
//! ```

pub mod ast;
mod error;
mod layout;
mod render;
mod theme;
mod validate;

pub use error::{Error, Result};
pub use render::{Options, render_png, render_svg};
pub use theme::Theme;

/// Parses and validates JSON `text`, and returns the diagram with any warnings.
///
/// `name` is shown in diagnostics.
pub fn load(name: &str, text: &str) -> Result<(ast::Diagram, Vec<String>)> {
    let mut diagram = serde_json::from_str(text).map_err(|error| Error::json(error, name, text))?;
    let warnings = validate::validate(&mut diagram)?;
    Ok((diagram, warnings))
}

/// Renders JSON `text` as PNG bytes. Warnings are dropped; use [`load`] and [`render_png`] to see
/// them.
pub fn render_str(text: &str, options: &Options) -> Result<Vec<u8>> {
    let (diagram, _) = load("input", text)?;
    render_png(&diagram, options)
}
