//! Deterministic layered layout with right-angled links.
//!
//! Nodes sit in rows. Links only run through the gaps between rows and to the right of
//! everything, so they never cross a node. Each group owns a vertical band of the canvas, so its
//! box never encloses a stranger.

use std::collections::{HashMap, VecDeque};

use petgraph::graph::{NodeIndex, UnGraph};

use crate::ast::{Diagram, Node};
use crate::theme::Theme;

const NODE_GAP: f32 = 48.0;
const BAND_GAP: f32 = 72.0;
/// Space kept for port labels and arrowheads next to a row.
const PORT_ZONE: f32 = 26.0;
const GROUP_TITLE: f32 = 22.0;
const GROUP_PAD: f32 = 16.0;
/// Height of one horizontal link track; a link label fits inside it.
const TRACK: f32 = 24.0;
const MIN_ROW_GAP: f32 = 76.0;
const MIN_SLOT: f32 = 28.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn center_x(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn union(&self, other: &Rect) -> Rect {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let (right, bottom) = (self.right().max(other.right()), self.bottom().max(other.bottom()));
        Rect { x, y, w: right - x, h: bottom - y }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// Index into `Diagram::edges`.
    pub edge: usize,
    /// Right-angled path, from the `from` node's border to the `to` node's border.
    pub points: Vec<(f32, f32)>,
    /// Centre of the link label.
    pub label: (f32, f32),
}

/// `nodes` and `groups` are parallel to the ones in the diagram.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub nodes: Vec<Rect>,
    pub groups: Vec<Rect>,
    pub routes: Vec<Route>,
}

/// Width of a text in a font size, bold or not.
pub type Measure<'a> = dyn Fn(&str, f32, bool) -> f32 + 'a;

/// Secondary lines shown in a node, below its description.
pub fn shown_props(node: &Node) -> impl Iterator<Item = &str> {
    ["os", "ip", "speed"].into_iter().filter_map(|key| node.properties.get(key)).map(String::as_str)
}

/// Where a link meets a node.
struct Attach {
    edge: usize,
    node: usize,
    other: usize,
    /// On the bottom border rather than the top one.
    bottom: bool,
    /// The only link on this side of the node, so it may leave the centre.
    alone: bool,
    port_width: f32,
    label_width: f32,
    x: f32,
}

/// One horizontal run of a link in the gap below row `gap`.
struct Hop {
    edge: usize,
    gap: usize,
    x: (f32, f32),
    /// Both ends go up to the same row.
    same_row: bool,
    label_width: f32,
    track: usize,
}

/// Lays out a validated diagram; links to unknown nodes are left out.
pub fn layout(diagram: &Diagram, theme: &Theme, measure: &Measure<'_>) -> Layout {
    let ids: HashMap<&str, usize> =
        diagram.nodes.iter().enumerate().map(|(i, node)| (node.id.as_str(), i)).collect();
    let index = |id: &str| ids.get(id).copied();

    let mut graph = UnGraph::<(), (usize, usize)>::default();
    for _ in &diagram.nodes {
        graph.add_node(());
    }
    // (edge index, from, to)
    let mut links = Vec::new();
    for (e, edge) in diagram.edges.iter().enumerate() {
        if let (Some(a), Some(b)) = (index(&edge.from.node), index(&edge.to.node)) {
            graph.add_edge(NodeIndex::new(a), NodeIndex::new(b), (a, b));
            links.push((e, a, b));
        }
    }
    let rank = ranks(&graph);
    let rows = rank.iter().max().map_or(0, |max| max + 1);

    // Two attachments per link: `from` at 2 * i, `to` at 2 * i + 1.
    let mut attaches = Vec::new();
    for &(e, a, b) in &links {
        let edge = &diagram.edges[e];
        let label = edge.label();
        let label_width = label.map_or(0.0, |l| measure(&l, theme.small_size, false) + 12.0);
        for (node, other, end) in [(a, b, &edge.from), (b, a, &edge.to)] {
            let port = end.port.as_deref();
            attaches.push(Attach {
                edge: e,
                node,
                other,
                bottom: rank[node] <= rank[other],
                alone: false,
                label_width,
                port_width: port.map_or(0.0, |p| measure(p, theme.small_size, false)),
                x: 0.0,
            });
        }
    }

    let mut nodes: Vec<Rect> = diagram.nodes.iter().map(|n| node_size(n, theme, measure)).collect();
    for (i, node) in nodes.iter_mut().enumerate() {
        for bottom in [false, true] {
            let side = attaches.iter().filter(|a| a.node == i && a.bottom == bottom);
            node.w = node.w.max(side.map(slot_width).sum::<f32>() + 20.0);
        }
    }

    place_columns(diagram, &index, &graph, &rank, rows, &mut nodes, &|title| {
        measure(title, theme.small_size, true) + 20.0
    });
    let content_right = nodes.iter().map(Rect::right).fold(0.0, f32::max);
    place_slots(&mut attaches, &nodes, &rank);

    let mut hops = Vec::new();
    let mut lane = content_right + GROUP_PAD;
    for (i, &(e, a, b)) in links.iter().enumerate() {
        let (from, to) = (attaches[2 * i].x, attaches[2 * i + 1].x);
        let (top, low) = (rank[a].min(rank[b]), rank[a].max(rank[b]));
        let (top_x, low_x) = if rank[a] <= rank[b] { (from, to) } else { (to, from) };
        let label_width = attaches[2 * i].label_width;
        let hop = |gap, x, label_width| Hop {
            edge: e,
            gap,
            x,
            same_row: top == low,
            label_width,
            track: 0,
        };
        if low - top <= 1 {
            hops.push(hop(top, (top_x, low_x), label_width));
        } else {
            // Rows in between may be in the way, so go around on the right.
            lane += 20.0;
            hops.push(hop(top, (top_x, lane), label_width));
            hops.push(hop(low - 1, (lane, low_x), 0.0));
        }
    }
    let tracks = assign_tracks(&mut hops, rows);

    let group_members: Vec<Vec<usize>> = diagram
        .groups
        .iter()
        .map(|g| g.members.iter().filter_map(|id| index(id)).collect())
        .collect();
    let mut titled = vec![false; rows];
    for members in &group_members {
        if let Some(row) = members.iter().map(|&n| rank[n]).min() {
            titled[row] = true;
        }
    }
    let row_bottom = place_rows(&mut nodes, &rank, &tracks, &titled);

    let track_y = |hop: &Hop| row_bottom[hop.gap] + PORT_ZONE + (hop.track as f32 + 0.5) * TRACK;
    let mut routes = Vec::new();
    for (i, &(e, a, b)) in links.iter().enumerate() {
        let start = (attaches[2 * i].x, border(&nodes[a], attaches[2 * i].bottom));
        let end = (attaches[2 * i + 1].x, border(&nodes[b], attaches[2 * i + 1].bottom));
        let mut runs = Vec::new();
        for hop in hops.iter().filter(|h| h.edge == e) {
            runs.extend([(hop.x.0, track_y(hop)), (hop.x.1, track_y(hop))]);
        }
        let label = match runs[..] {
            [(x0, y), (x1, _), ..] => ((x0 + x1) / 2.0, y),
            _ => start,
        };
        if rank[a] > rank[b] {
            runs.reverse();
        }
        let mut points = vec![start];
        points.extend(runs);
        points.push(end);
        if points.iter().all(|p| p.0 == start.0) {
            points = vec![start, end];
        }
        routes.push(Route { edge: e, points, label });
    }

    let groups = group_members.iter().map(|members| group_box(members, &nodes)).collect();
    Layout { nodes, groups, routes }
}

/// BFS depth from the best-connected node of each component, as a row number.
///
/// A neighbour written on the left of that node (`neighbour -- node`) goes above it together with
/// everything found through it; the rest goes below.
fn ranks(graph: &UnGraph<(), (usize, usize)>) -> Vec<usize> {
    let degree = |n: NodeIndex| graph.edges(n).count();
    let mut roots: Vec<NodeIndex> = graph.node_indices().collect();
    // Stable, so ties keep the order of declaration.
    roots.sort_by_key(|&n| std::cmp::Reverse(degree(n)));

    let mut depth: Vec<Option<i64>> = vec![None; graph.node_count()];
    for root in roots {
        if depth[root.index()].is_some() {
            continue;
        }
        depth[root.index()] = Some(0);
        let mut queue = VecDeque::from([(root, 0i64)]);
        while let Some((node, d)) = queue.pop_front() {
            // petgraph iterates from the newest edge to the oldest.
            let mut edges: Vec<_> = graph.edges(node).collect();
            edges.reverse();
            for edge in edges {
                let (from, to) = *edge.weight();
                let next = if from == node.index() { to } else { from };
                if depth[next].is_none() {
                    let step = if d == 0 { if from == next { -1 } else { 1 } } else { d.signum() };
                    depth[next] = Some(d + step);
                    queue.push_back((NodeIndex::new(next), d + step));
                }
            }
        }
    }
    let lowest = depth.iter().flatten().min().copied().unwrap_or(0);
    depth.iter().map(|d| (d.unwrap_or(0) - lowest) as usize).collect()
}

fn node_size(node: &Node, theme: &Theme, measure: &Measure<'_>) -> Rect {
    let mut w = theme.node_size.0;
    for (i, line) in node.label().lines().enumerate() {
        let size = if i == 0 { theme.label_size } else { theme.text_size };
        w = w.max(measure(line, size, i == 0) + 28.0);
    }
    for prop in shown_props(node) {
        w = w.max(measure(prop, theme.small_size, false) + 28.0);
    }
    Rect { x: 0.0, y: 0.0, w, h: theme.node_size.1.max(content_height(node, theme) + 24.0) }
}

/// Height of the icon and all text lines of a node.
pub fn content_height(node: &Node, theme: &Theme) -> f32 {
    let extra_lines = node.label().lines().count().saturating_sub(1) as f32;
    theme.icon_size
        + 4.0
        + theme.label_size
        + extra_lines * line_height(theme.text_size)
        + shown_props(node).count() as f32 * line_height(theme.small_size)
}

pub fn line_height(size: f32) -> f32 {
    size * 1.4
}

fn border(node: &Rect, bottom: bool) -> f32 {
    if bottom { node.bottom() } else { node.y }
}

fn slot_width(a: &Attach) -> f32 {
    MIN_SLOT.max(a.port_width + 26.0)
}

/// Orders the nodes of each row and sets their x positions.
fn place_columns(
    diagram: &Diagram,
    index: &dyn Fn(&str) -> Option<usize>,
    graph: &UnGraph<(), (usize, usize)>,
    rank: &[usize],
    rows: usize,
    nodes: &mut [Rect],
    title_width: &dyn Fn(&str) -> f32,
) {
    // shortcut: bands keep declaration order, ungrouped nodes first; reorder them by links if
    // diagrams with many groups get long horizontal runs.
    let mut band = vec![0; nodes.len()];
    for (g, group) in diagram.groups.iter().enumerate() {
        for n in group.members.iter().filter_map(|id| index(id)) {
            if band[n] == 0 {
                band[n] = g + 1;
            }
        }
    }
    let mut cells = vec![vec![Vec::new(); rows]; diagram.groups.len() + 1];
    for n in 0..nodes.len() {
        cells[band[n]][rank[n]].push(n);
    }

    set_x(diagram, &cells, nodes, title_width);
    // Barycenter heuristic: sweep down and up, sorting each row by the mean x of its neighbours.
    for sweep in 0..6 {
        for step in 0..rows {
            let row = if sweep % 2 == 0 { step } else { rows - 1 - step };
            for band in &mut cells {
                band[row].sort_by(|&a, &b| {
                    let mean = |n: usize| {
                        let xs: Vec<f32> = graph
                            .neighbors(NodeIndex::new(n))
                            .filter(|m| rank[m.index()] != row)
                            .map(|m| nodes[m.index()].center_x())
                            .collect();
                        let count = xs.len() as f32;
                        if xs.is_empty() {
                            nodes[n].center_x()
                        } else {
                            xs.iter().sum::<f32>() / count
                        }
                    };
                    mean(a).total_cmp(&mean(b))
                });
            }
            set_x(diagram, &cells, nodes, title_width);
        }
    }
}

/// Centres every row of every band within the band.
fn set_x(
    diagram: &Diagram,
    cells: &[Vec<Vec<usize>>],
    nodes: &mut [Rect],
    title_width: &dyn Fn(&str) -> f32,
) {
    let mut left = 0.0;
    for (b, band) in cells.iter().enumerate() {
        if band.iter().all(Vec::is_empty) {
            continue;
        }
        let row_width = |row: &Vec<usize>, nodes: &[Rect]| {
            let gaps = row.len().saturating_sub(1) as f32 * NODE_GAP;
            row.iter().map(|&n| nodes[n].w).sum::<f32>() + gaps
        };
        let title = if b == 0 { 0.0 } else { title_width(&diagram.groups[b - 1].title) };
        let width = band.iter().map(|row| row_width(row, nodes)).fold(title, f32::max);
        for row in band {
            let mut x = left + (width - row_width(row, nodes)) / 2.0;
            for &n in row {
                nodes[n].x = x;
                x += nodes[n].w + NODE_GAP;
            }
        }
        left += width + BAND_GAP;
    }
}

/// Spreads the links of each node side along the border.
fn place_slots(attaches: &mut [Attach], nodes: &[Rect], rank: &[usize]) {
    for (n, node) in nodes.iter().enumerate() {
        for bottom in [false, true] {
            let mut side: Vec<usize> = (0..attaches.len())
                .filter(|&i| attaches[i].node == n && attaches[i].bottom == bottom)
                .collect();
            // Links to the same node keep their order, mirrored when they turn back to this row.
            let key = |i: usize| {
                let a = &attaches[i];
                let around = rank[a.other].abs_diff(rank[n]) > 1;
                let toward = if around { f32::MAX } else { nodes[a.other].center_x() };
                let mirrored = rank[a.other] == rank[n] && toward < node.center_x();
                (toward, if mirrored { -(a.edge as i64) } else { a.edge as i64 })
            };
            side.sort_by(|&i, &j| {
                let (a, b) = (key(i), key(j));
                a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
            });
            if let [only] = side[..] {
                attaches[only].x = node.center_x();
                attaches[only].alone = true;
                continue;
            }
            let needed: f32 = side.iter().map(|&i| slot_width(&attaches[i])).sum();
            let spare = (node.w - 20.0 - needed) / side.len().max(1) as f32;
            let mut x = node.x + 10.0;
            for i in side {
                attaches[i].x = x + spare / 2.0 + MIN_SLOT / 2.0;
                x += slot_width(&attaches[i]) + spare;
            }
        }
    }

    // Straighten links whose jog would be tiny or hidden behind the label, and keep others off
    // the same vertical.
    for i in 0..attaches.len() {
        let partner = i ^ 1;
        if attaches[i].bottom {
            continue;
        }
        let row = rank[attaches[i].node];
        if rank[attaches[partner].node] + 1 == row {
            let hidden = attaches[i].label_width.max(40.0);
            let can_move = |from: usize, to: usize| {
                let (a, x) = (&attaches[from], attaches[to].x);
                let node = &nodes[a.node];
                let inside = node.x + 16.0 < x && x < node.right() - 16.0;
                inside && (a.x - x).abs() < if a.alone { hidden } else { 10.0 }
            };
            if can_move(i, partner) {
                attaches[i].x = attaches[partner].x;
                continue;
            }
            if can_move(partner, i) {
                attaches[partner].x = attaches[i].x;
                continue;
            }
        }
        let x = attaches[i].x;
        let taken = |x: f32| {
            let mut above = attaches.iter().filter(|a| a.bottom && rank[a.node] + 1 == row);
            above.any(|a| a.edge != attaches[i].edge && (a.x - x).abs() < 8.0)
        };
        let free = [0.0, 9.0, -9.0].into_iter().map(|d| x + d).find(|&x| !taken(x));
        attaches[i].x = free.unwrap_or(x);
    }
}

/// Gives overlapping horizontal runs of a gap different tracks; returns the track count per gap.
fn assign_tracks(hops: &mut [Hop], rows: usize) -> Vec<usize> {
    let span = |h: &Hop| {
        let mid = (h.x.0 + h.x.1) / 2.0;
        let half = ((h.x.1 - h.x.0).abs().max(h.label_width)) / 2.0 + 8.0;
        (mid - half, mid + half)
    };
    let mut counts = vec![0; rows];
    let mut order: Vec<usize> = (0..hops.len()).collect();
    // Turn-backs first, inner ones on top; then runs from the outside in, so that parallel links
    // going the same way do not cross each other.
    let key = |h: &Hop| match h.x {
        (a, b) if h.same_row => (0, (a - b).abs()),
        (a, b) if b < a => (1, a),
        (a, _) => (2, -a),
    };
    order.sort_by(|&i, &j| {
        let (a, b) = (key(&hops[i]), key(&hops[j]));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    for (done, &i) in order.iter().enumerate() {
        let hop = &hops[i];
        if hop.x.0 == hop.x.1 && hop.label_width == 0.0 {
            continue;
        }
        let (left, right) = span(hop);
        let overlapping = order[..done].iter().map(|&j| &hops[j]).filter(|h| {
            let (l, r) = span(h);
            h.gap == hop.gap && l < right && left < r
        });
        let track = overlapping.map(|h| h.track + 1).max().unwrap_or(0);
        counts[hop.gap] = counts[hop.gap].max(track + 1);
        hops[i].track = track;
    }
    counts
}

/// Sets y positions and returns the bottom of each row.
fn place_rows(nodes: &mut [Rect], rank: &[usize], tracks: &[usize], titled: &[bool]) -> Vec<f32> {
    let mut bottoms = Vec::new();
    let mut top = 0.0;
    for (row, &count) in tracks.iter().enumerate() {
        let in_row = || (0..rank.len()).filter(|&n| rank[n] == row);
        let height = in_row().map(|n| nodes[n].h).fold(0.0, f32::max);
        for n in in_row() {
            nodes[n].y = top + (height - nodes[n].h) / 2.0;
        }
        bottoms.push(top + height);
        let title = if titled.get(row + 1) == Some(&true) { GROUP_TITLE } else { 0.0 };
        let gap = 2.0 * PORT_ZONE + count as f32 * TRACK + title;
        top += height + gap.max(MIN_ROW_GAP);
    }
    bottoms
}

fn group_box(members: &[usize], nodes: &[Rect]) -> Rect {
    let inner = members.iter().map(|&n| nodes[n]).reduce(|a, b| a.union(&b));
    let r = inner.unwrap_or(Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 });
    let above = PORT_ZONE + GROUP_TITLE;
    Rect {
        x: r.x - GROUP_PAD,
        y: r.y - above,
        w: r.w + 2.0 * GROUP_PAD,
        h: r.h + above + PORT_ZONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load;

    /// A dense case: parallel links, self-loops, links across rows, two groups, a lone node.
    const DENSE: &str = r#"{
        "nodes": [{ "id": "lone", "kind": "laptop" }],
        "connections": [
            { "from": "a.p1", "to": "hub.in1", "type": "usb", "label": "one" },
            { "from": "b", "to": "hub", "type": "usb" },
            { "from": "hub.out1", "to": "c.x", "op": "-->", "type": "hdmi", "label": "first" },
            { "from": "hub.out2", "to": "c.y", "op": "<->", "type": "usbc", "label": "second" },
            { "from": "hub", "to": "d", "type": "ethernet", "label": "a rather long label on this link" },
            { "from": "hub", "to": "e" },
            { "from": "c", "to": "d", "type": "other", "label": "same row" },
            { "from": "c", "to": "d", "type": "other", "label": "same row again" },
            { "from": "e", "to": "a", "op": "~~", "type": "wifi", "label": "around" },
            { "from": "f", "to": "b" },
            { "from": "f", "to": "g" },
            { "from": "e", "to": "g", "type": "fiber", "label": "far around" },
            { "from": "d", "to": "d", "type": "serial", "label": "self" }
        ],
        "groups": [
            { "title": "One", "members": ["hub", "c"] },
            { "title": "A group with a long title", "members": ["e"] }
        ]
    }"#;

    fn run(text: &str) -> (Diagram, Layout) {
        let diagram = load("test", text).unwrap().0;
        let measure = |s: &str, size: f32, _: bool| s.chars().count() as f32 * size * 0.6;
        let layout = layout(&diagram, &Theme::light(), &measure);
        (diagram, layout)
    }

    fn overlap(a: &Rect, b: &Rect) -> bool {
        a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
    }

    fn node<'a>(d: &Diagram, l: &'a Layout, id: &str) -> &'a Rect {
        &l.nodes[d.nodes.iter().position(|n| n.id == id).unwrap()]
    }

    #[test]
    fn links_run_at_right_angles_between_borders_and_never_cross_nodes() {
        let (d, l) = run(DENSE);
        assert_eq!(l.routes.len(), d.edges.len());
        for route in &l.routes {
            let edge = &d.edges[route.edge];
            for (point, id) in
                [(route.points[0], &edge.from.node), (*route.points.last().unwrap(), &edge.to.node)]
            {
                let rect = node(&d, &l, id);
                assert!(point.1 == rect.y || point.1 == rect.bottom(), "{id}: {point:?} {rect:?}");
                assert!(rect.x < point.0 && point.0 < rect.right());
            }
            for pair in route.points.windows(2) {
                let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
                assert!(x0 == x1 || y0 == y1);
                let segment =
                    Rect { x: x0.min(x1), y: y0.min(y1), w: (x1 - x0).abs(), h: (y1 - y0).abs() };
                for rect in &l.nodes {
                    assert!(!overlap(&segment, rect), "{edge:?} crosses a node");
                }
            }
        }
    }

    #[test]
    fn nodes_and_link_labels_do_not_overlap() {
        let (d, l) = run(DENSE);
        for (i, a) in l.nodes.iter().enumerate() {
            assert!(l.nodes[..i].iter().all(|b| !overlap(a, b)));
        }
        let pills: Vec<Rect> = l
            .routes
            .iter()
            .filter_map(|r| {
                let w = d.edges[r.edge].label()?.len() as f32 * 11.0 * 0.6;
                Some(Rect { x: r.label.0 - w / 2.0, y: r.label.1 - 9.0, w, h: 18.0 })
            })
            .collect();
        for (i, a) in pills.iter().enumerate() {
            assert!(pills[..i].iter().chain(&l.nodes).all(|b| !overlap(a, b)), "label {i}");
        }
    }

    #[test]
    fn groups_enclose_exactly_their_members() {
        let (d, l) = run(DENSE);
        for (group, rect) in d.groups.iter().zip(&l.groups) {
            for (n, node) in d.nodes.iter().zip(&l.nodes) {
                let member = group.members.contains(&n.id);
                assert_eq!(overlap(rect, node), member, "{} in {}", n.id, group.title);
            }
        }
        assert!(!overlap(&l.groups[0], &l.groups[1]));
    }

    #[test]
    fn left_hand_neighbours_go_above_the_hub() {
        let (d, l) = run(
            r#"{ "connections": [{ "from": "key", "to": "pc" }, { "from": "pc", "to": "m1" }, { "from": "pc", "to": "m2" }] }"#,
        );
        let y = |id| node(&d, &l, id).y;
        assert!(y("key") < y("pc") && y("pc") < y("m1") && y("m1") == y("m2"));
    }

    #[test]
    fn same_input_gives_the_same_layout() {
        assert_eq!(run(DENSE).1, run(DENSE).1);
    }

    #[test]
    fn empty_diagram() {
        assert!(run("{}").1.nodes.is_empty());
    }
}
