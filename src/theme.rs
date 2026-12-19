//! Every colour and size used by layout and rendering.

use crate::ast::{LinkKind, NodeKind};

#[derive(Debug, Clone)]
pub struct Theme {
    pub background: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    /// Fill and border of a node without an accent.
    pub node: (&'static str, &'static str),
    /// Fill and border of monitors.
    pub display: (&'static str, &'static str),
    /// Fill and border of docks.
    pub dock: (&'static str, &'static str),
    pub group: (&'static str, &'static str),

    /// Minimum node size; nodes grow only when their content does not fit.
    pub node_size: (f32, f32),
    pub corner_radius: f32,
    pub icon_size: f32,
    pub title_size: f32,
    pub label_size: f32,
    pub text_size: f32,
    /// Text size of properties, ports, groups and the legend.
    pub small_size: f32,
    pub link_width: f32,
    pub margin: f32,
}

impl Theme {
    pub fn light() -> Self {
        Self {
            background: "#ffffff",
            text: "#1f2937",
            muted: "#6b7280",
            node: ("#f8fafc", "#64748b"),
            display: ("#eff6ff", "#3b82f6"),
            dock: ("#f0fdfa", "#0d9488"),
            group: ("#f3f4f6", "#9ca3af"),
            node_size: (160.0, 90.0),
            corner_radius: 9.0,
            icon_size: 24.0,
            title_size: 16.0,
            label_size: 15.0,
            text_size: 13.0,
            small_size: 11.0,
            link_width: 2.5,
            margin: 40.0,
        }
    }

    /// Colours sampled from the reference image, lenovo-connection-setup.png.
    pub fn dark() -> Self {
        Self {
            background: "#1b1b1b",
            text: "#f0f0f0",
            muted: "#a3a9b3",
            node: ("#242629", "#64748b"),
            display: ("#1e232d", "#3b82f6"),
            dock: ("#1a2a28", "#0d9488"),
            group: ("#202123", "#52525b"),
            ..Self::light()
        }
    }

    pub fn node_colors(&self, kind: NodeKind) -> (&'static str, &'static str) {
        match kind {
            NodeKind::Monitor => self.display,
            NodeKind::Dock => self.dock,
            _ => self.node,
        }
    }

    /// Name, colour and dash pattern (empty for solid) of a connection type.
    pub fn link(&self, kind: LinkKind) -> (&'static str, &'static str, &'static str) {
        match kind {
            LinkKind::Ethernet => ("Ethernet", "#16a34a", ""),
            LinkKind::Wifi => ("Wi-Fi", "#0ea5e9", "8 6"),
            LinkKind::Usb => ("USB", "#64748b", ""),
            LinkKind::UsbC => ("USB-C", "#8b5cf6", ""),
            LinkKind::Thunderbolt => ("Thunderbolt", "#ca8a04", ""),
            LinkKind::Hdmi => ("HDMI", "#0d9488", ""),
            LinkKind::DisplayPort => ("DisplayPort", "#3b82f6", ""),
            LinkKind::Vga => ("VGA", "#a16207", "14 4"),
            LinkKind::Serial => ("Serial", "#b45309", "4 4"),
            LinkKind::Bluetooth => ("Bluetooth", "#6366f1", "2 5"),
            LinkKind::Fiber => ("Fiber", "#f97316", "14 4 3 4"),
            LinkKind::Power => ("Power", "#ef4444", "18 5"),
            LinkKind::Other => ("Other", "#db2777", "6 4"),
        }
    }
}
