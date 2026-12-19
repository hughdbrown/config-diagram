//! Every consistent diagram renders, whatever its shape and texts.
#![no_main]

use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use netdiagram::{Error, Options, Theme, load, render_png};
use serde_json::json;

const KINDS: [&str; 5] = ["laptop", "monitor", "dock", "internet", "unknown"];
const TYPES: [&str; 5] = ["ethernet", "wifi", "usbc", "other", "unknown"];
const OPS: [&str; 4] = ["<->", "-->", "--", "~~"];

#[derive(Arbitrary, Debug)]
struct Input {
    title: Option<String>,
    nodes: Vec<(u8, Option<String>, Option<String>)>,
    links: Vec<Link>,
    groups: Vec<(String, u8, Vec<u8>)>,
}

#[derive(Arbitrary, Debug)]
struct Link {
    from: (u8, Option<String>),
    to: (u8, Option<String>),
    op: u8,
    kind: u8,
    label: Option<String>,
}

/// Few distinct ids, so that links often meet.
fn id(n: u8) -> String {
    format!("n{}", n % 16)
}

fn endpoint((node, port): &(u8, Option<String>)) -> String {
    match port {
        Some(port) => format!("{}.{port}", id(*node)),
        None => id(*node),
    }
}

fn pick(choices: &[&'static str], n: u8) -> &'static str {
    choices[usize::from(n) % choices.len()]
}

fuzz_target!(|input: Input| {
    let nodes = input.nodes.iter().take(16).enumerate().map(|(i, (kind, description, os))| {
        let properties = os.as_ref().map_or(json!({}), |os| json!({ "os": os }));
        json!({ "id": format!("n{i}"), "kind": pick(&KINDS, *kind), "description": description, "properties": properties })
    });
    let links = input.links.iter().map(|link| {
        json!({
            "from": endpoint(&link.from), "to": endpoint(&link.to), "label": link.label,
            "op": pick(&OPS, link.op), "type": pick(&TYPES, link.kind),
        })
    });
    let groups = input.groups.iter().map(|(title, first, rest)| {
        let members: Vec<_> = std::iter::once(first).chain(rest).map(|&n| id(n)).collect();
        json!({ "title": title, "members": members })
    });
    let text = json!({
        "title": input.title,
        "nodes": nodes.collect::<Vec<_>>(),
        "connections": links.collect::<Vec<_>>(),
        "groups": groups.collect::<Vec<_>>(),
    });

    let (diagram, _) = load("fuzz", &text.to_string()).expect("the diagram is consistent");
    // A small scale keeps rasterizing fast.
    match render_png(&diagram, &Options { theme: Theme::light(), scale: 0.2 }) {
        Ok(_) | Err(Error::ImageSize { .. }) => {}
        Err(error) => panic!("{error:?}"),
    }
});
