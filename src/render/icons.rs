//! Line icons on a 24x24 grid, as SVG path data.

use crate::ast::NodeKind;

pub fn path(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Computer => "M2 5h13v10H2z M8.500 15v4 M5 19h7 M18 5h4v14h-4z M19.500 8h1",
        NodeKind::Laptop => "M5 5h14v10H5z M2 19h20l-3-4H5z",
        NodeKind::Desktop => "M7 2h10v20H7z M10 6h4 M10 9h4 M12 17v.5",
        NodeKind::Server => {
            "M3 3h18v5H3z M3 10h18v5H3z M3 17h18v5H3z M6 5.500h1 M6 12.500h1 M6 19.500h1"
        }
        NodeKind::Router => "M3 13h18v7H3z M7 13V4 M17 13V4 M7 16.500h1 M11 16.500h1 M15 16.500h2",
        NodeKind::Switch => "M2 8h20v9H2z M5 12h2v2H5z M9 12h2v2H9z M13 12h2v2h-2z M17 12h2v2h-2z",
        NodeKind::Firewall => {
            "M3 4h18v16H3z M3 9.300h18 M3 14.600h18 M12 4v5.300 M8 9.300v5.300 M16 9.300v5.300 M12 14.600V20"
        }
        NodeKind::Phone => "M7 2h10v20H7z M11 19h2",
        NodeKind::Tablet => "M4 2h16v20H4z M11 19h2",
        NodeKind::Monitor => "M2 4h20v13H2z M12 17v4 M7 21h10",
        NodeKind::Dock => "M2 9h20v7H2z M5 12.500h3 M11 12.500h2 M16 12.500h3 M5 16v3 M19 16v3",
        NodeKind::Printer => "M6 9V3h12v6 M6 17H3V9h18v8h-3 M6 14h12v7H6z",
        NodeKind::Storage => {
            "M4 6a8 3 0 0 1 16 0a8 3 0 0 1-16 0 M4 6v12a8 3 0 0 0 16 0V6 M4 12a8 3 0 0 0 16 0"
        }
        NodeKind::Internet => {
            "M7 19a4.500 4.500 0 0 1-.5-9a6 6 0 0 1 11.500 1.500a3.800 3.800 0 0 1 0 7.500z"
        }
        NodeKind::Device => {
            "M6 6h12v12H6z M9 6V3 M15 6V3 M9 21v-3 M15 21v-3 M6 9H3 M6 15H3 M21 9h-3 M21 15h-3"
        }
    }
}
