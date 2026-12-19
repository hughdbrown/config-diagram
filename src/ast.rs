//! The input format, as Rust types.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Declares an enum whose variants each have a fixed spelling in the input.
macro_rules! keywords {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn from_keyword(word: &str) -> Option<Self> {
                match word { $($text => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

keywords! {
    /// What a node is; selects its icon and colours.
    NodeKind {
        Computer = "computer",
        Laptop = "laptop",
        Desktop = "desktop",
        Server = "server",
        Router = "router",
        Switch = "switch",
        Firewall = "firewall",
        Phone = "phone",
        Tablet = "tablet",
        Monitor = "monitor",
        Dock = "dock",
        Printer = "printer",
        Storage = "storage",
        Internet = "internet",
        Device = "device",
    }
}

keywords! {
    /// The medium of a connection; selects its colour and dash style.
    LinkKind {
        Ethernet = "ethernet",
        Wifi = "wifi",
        Usb = "usb",
        UsbC = "usbc",
        Thunderbolt = "thunderbolt",
        Hdmi = "hdmi",
        DisplayPort = "displayport",
        Vga = "vga",
        Serial = "serial",
        Bluetooth = "bluetooth",
        Fiber = "fiber",
        Power = "power",
        Other = "other",
    }
}

/// Connection operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum LinkOp {
    #[serde(rename = "<->")]
    Both,
    #[serde(rename = "-->")]
    Directed,
    #[default]
    #[serde(rename = "--")]
    Plain,
    #[serde(rename = "~~")]
    Wireless,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diagram {
    pub title: Option<String>,
    #[serde(default)]
    pub nodes: Vec<Node>,
    #[serde(default, rename = "connections")]
    pub edges: Vec<Edge>,
    #[serde(default)]
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    /// As written; see [`Node::kind`].
    #[serde(rename = "kind")]
    pub kind_name: String,
    /// Display text; lines after the first are drawn smaller.
    pub description: Option<String>,
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
}

impl Node {
    /// Unknown kinds are generic devices.
    pub fn kind(&self) -> NodeKind {
        NodeKind::from_keyword(&self.kind_name).unwrap_or(NodeKind::Device)
    }

    pub fn label(&self) -> &str {
        self.description.as_deref().unwrap_or(&self.id)
    }
}

/// Written as `"node"` or `"node.port"`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "String")]
pub struct Endpoint {
    pub node: String,
    pub port: Option<String>,
}

impl From<String> for Endpoint {
    fn from(text: String) -> Self {
        match text.split_once('.') {
            Some((node, port)) => Self { node: node.to_owned(), port: Some(port.to_owned()) },
            None => Self { node: text, port: None },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub from: Endpoint,
    pub to: Endpoint,
    #[serde(default)]
    pub op: LinkOp,
    /// As written; see [`Edge::kind`].
    #[serde(rename = "type")]
    pub type_name: Option<String>,
    #[serde(rename = "label")]
    pub label_text: Option<String>,
}

impl Edge {
    fn known_kind(&self) -> Option<LinkKind> {
        self.type_name.as_deref().map_or(Some(LinkKind::Other), LinkKind::from_keyword)
    }

    /// Unknown and missing types are `Other`.
    pub fn kind(&self) -> LinkKind {
        self.known_kind().unwrap_or(LinkKind::Other)
    }

    /// Text on the link, which includes the type when it is unknown.
    pub fn label(&self) -> Option<String> {
        let unknown = self.type_name.as_ref().filter(|_| self.known_kind().is_none());
        match (unknown, &self.label_text) {
            (Some(name), Some(label)) => Some(format!("{name}: {label}")),
            (name, label) => name.or(label.as_ref()).cloned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub title: String,
    pub members: Vec<String>,
}
