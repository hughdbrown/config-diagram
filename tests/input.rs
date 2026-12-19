//! What the JSON format accepts, warns about and rejects.

use netdiagram::ast::{LinkKind, LinkOp, NodeKind};
use netdiagram::load;

fn error(json: &str) -> String {
    load("test.json", json).unwrap_err().to_string()
}

fn warnings(json: &str) -> Vec<String> {
    load("test.json", json).unwrap().1
}

#[test]
fn operators_types_ports_and_defaults() {
    for (name, op) in [
        ("<->", LinkOp::Both),
        ("-->", LinkOp::Directed),
        ("--", LinkOp::Plain),
        ("~~", LinkOp::Wireless),
    ] {
        let json = format!(r#"{{"connections": [{{"from": "a", "to": "b", "op": "{name}"}}]}}"#);
        assert_eq!(load("test.json", &json).unwrap().0.edges[0].op, op);
    }
    let json = r#"{"connections": [
        {"from": "sw.ge-0/1.5", "to": "nas"},
        {"from": "a", "to": "b", "type": "kvm"},
        {"from": "a", "to": "b", "type": "kvm", "label": "desk"},
        {"from": "a", "to": "b", "type": "usbc", "label": "90 W"}
    ]}"#;
    let edges = load("test.json", json).unwrap().0.edges;
    assert_eq!(edges[0].from.node, "sw");
    assert_eq!(edges[0].from.port.as_deref(), Some("ge-0/1.5"));
    assert_eq!(
        (edges[0].op, edges[0].kind(), edges[0].label()),
        (LinkOp::Plain, LinkKind::Other, None)
    );
    assert_eq!((edges[1].kind(), edges[1].label().as_deref()), (LinkKind::Other, Some("kvm")));
    assert_eq!(edges[2].label().as_deref(), Some("kvm: desk"));
    assert_eq!((edges[3].kind(), edges[3].label().as_deref()), (LinkKind::UsbC, Some("90 W")));
}

#[test]
fn json_errors_carry_line_and_column() {
    for (json, message) in [
        ("{\n\"nodes\": [}", "line 2 column 11"),
        ("", "line 1 column 0"),
        (r#"{"nodes": [{"id": "a"}]}"#, "missing field `kind`"),
        (r#"{"nodes": [{"id": "a", "kind": "laptop", "desc": "x"}]}"#, "unknown field `desc`"),
        (r#"{"connections": [{"from": "a", "to": "b", "op": "->"}]}"#, "unknown variant `->`"),
        (r#"{"edges": []}"#, "unknown field `edges`"),
    ] {
        let error = error(json);
        assert!(error.contains(message) && error.contains(" at line "), "{json}: {error}");
    }
}

#[test]
fn inconsistent_diagrams_are_errors() {
    let twice = r#"{"nodes": [{"id": "a", "kind": "laptop"}, {"id": "a", "kind": "router"}]}"#;
    assert_eq!(error(twice), "node `a` is declared twice");
    let empty = r#"{"groups": [{"title": "G", "members": []}]}"#;
    assert_eq!(error(empty), "group \"G\" has no members");
    for json in [
        r#"{"nodes": [{"id": "a.b", "kind": "laptop"}]}"#,
        r#"{"connections": [{"from": ".p", "to": "b"}]}"#,
        r#"{"groups": [{"title": "G", "members": ["a.b"]}]}"#,
    ] {
        assert!(error(json).contains("is not a node id"), "{json}");
    }
}

#[test]
fn implicit_nodes_are_created_once() {
    let json = r#"{
        "connections": [{"from": "a", "to": "b"}, {"from": "b", "to": "c"}],
        "groups": [{"title": "G", "members": ["c", "d"]}]
    }"#;
    let (diagram, warnings) = load("test.json", json).unwrap();
    let ids: Vec<_> = diagram.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!((ids, warnings.len()), (vec!["a", "b", "c", "d"], 4));
}

#[test]
fn suspicious_input_warns() {
    let toaster = r#"{"nodes": [{"id": "t", "kind": "toaster"}]}"#;
    assert_eq!(warnings(toaster), ["node `t` has unknown kind `toaster`, using `device`"]);
    assert_eq!(load("test.json", toaster).unwrap().0.nodes[0].kind(), NodeKind::Device);
    let itself =
        r#"{"nodes": [{"id": "a", "kind": "laptop"}], "connections": [{"from": "a", "to": "a"}]}"#;
    assert_eq!(warnings(itself), ["node `a` is connected to itself"]);
    let shared = r#"{
        "nodes": [{"id": "a", "kind": "laptop"}],
        "groups": [{"title": "G", "members": ["a"]}, {"title": "H", "members": ["a"]}]
    }"#;
    assert_eq!(warnings(shared), ["node `a` is already in group \"G\"; the boxes may overlap"]);
}
