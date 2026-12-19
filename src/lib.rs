//! Reads a JSON description of devices and their connections.

pub mod ast;
mod error;
mod validate;

pub use error::{Error, Result};

/// Parses and validates JSON `text`, and returns the diagram with any warnings.
///
/// `name` is shown in diagnostics.
pub fn load(name: &str, text: &str) -> Result<(ast::Diagram, Vec<String>)> {
    let mut diagram = serde_json::from_str(text).map_err(|error| Error::json(error, name, text))?;
    let warnings = validate::validate(&mut diagram)?;
    Ok((diagram, warnings))
}
