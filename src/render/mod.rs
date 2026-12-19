//! Diagram to SVG to PNG.

mod icons;
mod svg;

use resvg::{tiny_skia, usvg};

use crate::ast::Diagram;
use crate::error::{Error, Result};
use crate::layout::layout;
use crate::theme::Theme;

const FONT_FAMILY: &str = "DejaVu Sans";
/// Keeps a typo in --scale from allocating gigabytes.
const MAX_SIDE: f32 = 16384.0;

#[derive(Debug, Clone)]
pub struct Options {
    pub theme: Theme,
    /// Output pixels per layout pixel.
    pub scale: f32,
}

impl Default for Options {
    fn default() -> Self {
        Self { theme: Theme::light(), scale: 2.0 }
    }
}

/// Renders a validated diagram as SVG text.
pub fn render_svg(diagram: &Diagram, theme: &Theme) -> String {
    svg_text(diagram, theme, &Fonts::bundled())
}

/// Renders a validated diagram as PNG bytes.
pub fn render_png(diagram: &Diagram, options: &Options) -> Result<Vec<u8>> {
    let fonts = Fonts::bundled();
    let tree = fonts.parse(&svg_text(diagram, &options.theme, &fonts))?;
    let width = (tree.size().width() * options.scale).ceil();
    let height = (tree.size().height() * options.scale).ceil();
    let valid = 1.0..=MAX_SIDE;
    let pixmap = if valid.contains(&width) && valid.contains(&height) {
        tiny_skia::Pixmap::new(width as u32, height as u32)
    } else {
        None
    };
    let mut pixmap = pixmap.ok_or(Error::ImageSize { width, height })?;
    let transform = tiny_skia::Transform::from_scale(options.scale, options.scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.encode_png().map_err(|error| Error::Encode(error.to_string()))
}

fn svg_text(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> String {
    let measure = |text: &str, size: f32, bold: bool| fonts.width(text, size, bold);
    svg::draw(diagram, &layout(diagram, theme, &measure), theme, &measure).to_string()
}

/// Replaces line breaks and characters that XML cannot carry with spaces.
fn printable(text: &str) -> String {
    text.replace(|c: char| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'), " ")
}

struct Fonts(usvg::FontdbResolver);

impl Fonts {
    /// Only the bundled fonts, so output does not depend on the machine.
    fn bundled() -> Self {
        Self(usvg::FontdbResolver::new(|| {
            let mut fonts = usvg::fontdb::Database::new();
            fonts.load_font_data(include_bytes!("../../assets/fonts/DejaVuSans.ttf").to_vec());
            fonts.load_font_data(include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf").to_vec());
            fonts
        }))
    }

    fn parse(&self, svg: &str) -> std::result::Result<usvg::Tree, usvg::Error> {
        let resolvers = usvg::Resolvers { font: &self.0, ..Default::default() };
        usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers)
    }

    /// Measures with the same shaping that draws the text.
    fn width(&self, text: &str, size: f32, bold: bool) -> f32 {
        let element = ::svg::node::element::Text::new(printable(text))
            .set("font-family", FONT_FAMILY)
            .set("font-size", size)
            .set("font-weight", if bold { "bold" } else { "normal" });
        let document = ::svg::Document::new().set("width", 1).set("height", 1).add(element);
        let tree = self.parse(&document.to_string()).ok();
        let bounds = tree.and_then(|tree| tree.root().abs_bounding_box());
        // Text without glyphs has no box; a rough width is enough for it.
        bounds.map_or(text.chars().count() as f32 * size * 0.6, |b| b.width())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_with_the_bundled_fonts() {
        let fonts = Fonts::bundled();
        let width = |text, size, bold| fonts.width(text, size, bold);
        // DejaVu Sans: "M" advances 1767 of 2048 units.
        assert!((width("MMMM", 20.0, false) - 4.0 * 20.0 * 1767.0 / 2048.0).abs() < 1.0);
        assert!(width("MMMM", 20.0, true) > width("MMMM", 20.0, false));
        assert!(width("a < b & c", 20.0, false) > width("a < b", 20.0, false));
    }
}
