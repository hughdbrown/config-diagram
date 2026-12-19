//! Draws a laid-out diagram as an SVG document.

use svg::Document;
use svg::node::element::{Group, Path, Polygon, Polyline, Rectangle, Text};

use super::icons;
use crate::ast::{Diagram, LinkKind, LinkOp, Node};
use crate::layout::{Layout, Measure, Rect, content_height, line_height, shown_props};
use crate::theme::Theme;

const ARROW: f32 = 10.0;
const LEGEND_ROW: f32 = 18.0;
const LEGEND_LINE: f32 = 34.0;

pub fn draw(diagram: &Diagram, layout: &Layout, theme: &Theme, measure: &Measure<'_>) -> Document {
    let mut groups = Group::new();
    let mut group_titles = Group::new();
    for (group, rect) in diagram.groups.iter().zip(&layout.groups) {
        groups = groups.add(rounded(rect, theme.corner_radius + 3.0, theme.group));
        let title =
            text(&group.title, (rect.x + 10.0, rect.y + 15.0), theme.small_size, theme.muted);
        group_titles = group_titles.add(title.set("font-weight", "bold"));
    }

    let mut bounds = layout
        .nodes
        .iter()
        .chain(&layout.groups)
        .copied()
        .reduce(|a, b| a.union(&b))
        .unwrap_or(Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 });

    let mut links = Group::new();
    let mut labels = Group::new();
    for route in &layout.routes {
        let edge = &diagram.edges[route.edge];
        let (_, color, dash) = theme.link(edge.kind());
        let dash = if edge.op == LinkOp::Wireless && dash.is_empty() { "8 6" } else { dash };
        let mut points = route.points.clone();
        for &(x, y) in &points {
            bounds = bounds.union(&Rect { x, y, w: 0.0, h: 0.0 });
        }
        let last = points.len() - 1;
        if matches!(edge.op, LinkOp::Both | LinkOp::Directed) {
            links = links.add(arrow(&mut points, last, last - 1, color));
        }
        if edge.op == LinkOp::Both {
            links = links.add(arrow(&mut points, 0, 1, color));
        }
        links = links.add(line(&points, color, dash, theme));

        if let Some(label) = &edge.label() {
            let w = measure(label, theme.small_size, false) + 12.0;
            let (x, y) = route.label;
            let pill = Rect { x: x - w / 2.0, y: y - 9.0, w, h: 18.0 };
            bounds = bounds.union(&pill);
            labels = labels.add(rounded(&pill, 9.0, (theme.background, "none"))).add(centered(
                label,
                (x, y + 4.0),
                theme.small_size,
                color,
            ));
        }
        for (end, point) in [(&edge.from, route.points[0]), (&edge.to, route.points[last])] {
            if let Some(port) = &end.port {
                let next =
                    if point == route.points[0] { route.points[1] } else { route.points[last - 1] };
                let y = if next.1 > point.1 { point.1 + 15.0 } else { point.1 - 7.0 };
                labels = labels.add(text(port, (point.0 + 8.0, y), theme.small_size, theme.muted));
                let w = measure(port, theme.small_size, false) + 8.0;
                bounds = bounds.union(&Rect { x: point.0, y, w, h: 0.0 });
            }
        }
    }

    let mut nodes = Group::new();
    for (node, rect) in diagram.nodes.iter().zip(&layout.nodes) {
        nodes = nodes.add(draw_node(node, rect, theme));
    }

    let mut heading = Group::new();
    if let Some(title) = &diagram.title {
        let w = measure(title, theme.title_size, true);
        let top = Rect { x: bounds.x, y: bounds.y - 40.0, w, h: 20.0 };
        heading = heading.add(
            text(title, (top.x, top.y + 14.0), theme.title_size, theme.text)
                .set("font-weight", "bold"),
        );
        bounds = bounds.union(&top);
    }
    let legend = draw_legend(diagram, theme, measure, &mut bounds);

    let canvas = Rect {
        x: (bounds.x - theme.margin).floor(),
        y: (bounds.y - theme.margin).floor(),
        w: (bounds.w + 2.0 * theme.margin).ceil(),
        h: (bounds.h + 2.0 * theme.margin).ceil(),
    };
    Document::new()
        .set("width", canvas.w)
        .set("height", canvas.h)
        .set("viewBox", (canvas.x, canvas.y, canvas.w, canvas.h))
        .set("font-family", super::FONT_FAMILY)
        .add(rounded(&canvas, 0.0, (theme.background, "none")))
        .add(groups)
        .add(links)
        .add(nodes)
        .add(group_titles)
        .add(labels)
        .add(heading)
        .add(legend)
}

fn draw_node(node: &Node, rect: &Rect, theme: &Theme) -> Group {
    let colors = theme.node_colors(node.kind());
    let scale = theme.icon_size / 24.0;
    let top = rect.y + (rect.h - content_height(node, theme)) / 2.0;
    let icon_x = rect.center_x() - theme.icon_size / 2.0;
    let icon = Path::new()
        .set("d", icons::path(node.kind()))
        .set("transform", format!("translate({} {}) scale({scale})", round(icon_x), round(top)))
        .set("fill", "none")
        .set("stroke", colors.1)
        .set("stroke-width", 1.6)
        .set("stroke-linejoin", "round")
        .set("stroke-linecap", "round");
    let mut group = Group::new().add(rounded(rect, theme.corner_radius, colors)).add(icon);

    let mut y = top + theme.icon_size + 4.0 + theme.label_size;
    for (i, line) in node.label().lines().enumerate() {
        if i == 0 {
            let label = centered(line, (rect.center_x(), y), theme.label_size, theme.text);
            group = group.add(label.set("font-weight", "bold"));
        } else {
            y += line_height(theme.text_size);
            group = group.add(centered(line, (rect.center_x(), y), theme.text_size, theme.text));
        }
    }
    for prop in shown_props(node) {
        y += line_height(theme.small_size);
        group = group.add(centered(prop, (rect.center_x(), y), theme.small_size, theme.muted));
    }
    group
}

/// Draws the used connection types below the content, aligned right, and extends `bounds`.
fn draw_legend(
    diagram: &Diagram,
    theme: &Theme,
    measure: &Measure<'_>,
    bounds: &mut Rect,
) -> Group {
    let used: Vec<LinkKind> = LinkKind::ALL
        .iter()
        .copied()
        .filter(|k| diagram.edges.iter().any(|e| e.kind() == *k))
        .collect();
    let mut legend = Group::new();
    if used.is_empty() {
        return legend;
    }
    let names = used.iter().map(|&k| measure(theme.link(k).0, theme.small_size, false));
    let w = names.fold(0.0, f32::max) + LEGEND_LINE + 28.0;
    let h = used.len() as f32 * LEGEND_ROW + 12.0;
    let frame = Rect { x: bounds.right().max(bounds.x + w) - w, y: bounds.bottom() + 24.0, w, h };
    *bounds = bounds.union(&frame);
    legend = legend.add(rounded(&frame, 6.0, (theme.background, theme.group.1)));
    for (i, &kind) in used.iter().enumerate() {
        let (name, color, dash) = theme.link(kind);
        let y = frame.y + 6.0 + (i as f32 + 0.5) * LEGEND_ROW;
        let x = frame.x + 10.0;
        legend = legend.add(line(&[(x, y), (x + LEGEND_LINE, y)], color, dash, theme)).add(text(
            name,
            (x + LEGEND_LINE + 8.0, y + 4.0),
            theme.small_size,
            theme.text,
        ));
    }
    legend
}

/// An arrowhead with its tip at `points[tip]`; pulls that point back so the line ends inside it.
fn arrow(points: &mut [(f32, f32)], tip: usize, before: usize, color: &str) -> Polygon {
    let ((x, y), (bx, by)) = (points[tip], points[before]);
    // Links have right angles, so exactly one of these is non-zero.
    let (dx, dy) = ((x - bx).clamp(-1.0, 1.0).round(), (y - by).clamp(-1.0, 1.0).round());
    let (base_x, base_y) = (x - dx * ARROW, y - dy * ARROW);
    points[tip] = (x - dx * ARROW * 0.8, y - dy * ARROW * 0.8);
    let side = ARROW * 0.5;
    let corners = [
        (x, y),
        (base_x + dy * side, base_y + dx * side),
        (base_x - dy * side, base_y - dx * side),
    ];
    Polygon::new().set("points", join(&corners)).set("fill", color)
}

fn line(points: &[(f32, f32)], color: &str, dash: &str, theme: &Theme) -> Polyline {
    let line = Polyline::new()
        .set("points", join(points))
        .set("fill", "none")
        .set("stroke", color)
        .set("stroke-width", theme.link_width)
        .set("stroke-linejoin", "round");
    if dash.is_empty() { line } else { line.set("stroke-dasharray", dash) }
}

fn rounded(rect: &Rect, radius: f32, (fill, stroke): (&str, &str)) -> Rectangle {
    Rectangle::new()
        .set("x", round(rect.x))
        .set("y", round(rect.y))
        .set("width", round(rect.w))
        .set("height", round(rect.h))
        .set("rx", radius)
        .set("fill", fill)
        .set("stroke", stroke)
        .set("stroke-width", 1.5)
}

fn text(content: &str, (x, y): (f32, f32), size: f32, color: &str) -> Text {
    Text::new(super::printable(content))
        .set("x", round(x))
        .set("y", round(y))
        .set("font-size", size)
        .set("fill", color)
}

fn centered(content: &str, at: (f32, f32), size: f32, color: &str) -> Text {
    text(content, at, size, color).set("text-anchor", "middle")
}

fn join(points: &[(f32, f32)]) -> String {
    let pairs: Vec<String> =
        points.iter().map(|(x, y)| format!("{},{}", round(*x), round(*y))).collect();
    pairs.join(" ")
}

/// Tenths of a pixel keep the SVG short and stable.
fn round(value: f32) -> f32 {
    (value * 10.0).round() / 10.0
}
