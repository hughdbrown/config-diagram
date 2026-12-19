//! Checks that need the whole diagram, and creation of implicit nodes.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::ast::{Diagram, Node, NodeKind};
use crate::error::{Error, Result};

/// Rejects bad or duplicate ids and empty groups, and declares ids that are only used.
pub fn validate(diagram: &mut Diagram) -> Result<Vec<String>> {
    let mut warnings = Vec::new();
    let mut ids = HashSet::new();
    for node in &diagram.nodes {
        check_id(&node.id)?;
        if !ids.insert(node.id.clone()) {
            return Err(Error::Invalid(format!("node `{}` is declared twice", node.id)));
        }
        if NodeKind::from_keyword(&node.kind_name).is_none() {
            let (id, kind) = (&node.id, &node.kind_name);
            warnings.push(format!("node `{id}` has unknown kind `{kind}`, using `device`"));
        }
    }

    for edge in &diagram.edges {
        if edge.from.node == edge.to.node {
            warnings.push(format!("node `{}` is connected to itself", edge.from.node));
        }
    }

    let mut group_of: HashMap<&str, &str> = HashMap::new();
    for group in &diagram.groups {
        if group.members.is_empty() {
            return Err(Error::Invalid(format!("group \"{}\" has no members", group.title)));
        }
        for id in &group.members {
            if let Some(first) = group_of.insert(id, &group.title) {
                warnings.push(format!(
                    "node `{id}` is already in group \"{first}\"; the boxes may overlap"
                ));
            }
        }
    }

    let ends = diagram.edges.iter().flat_map(|e| [&e.from.node, &e.to.node]);
    for id in ends.chain(diagram.groups.iter().flat_map(|g| &g.members)) {
        check_id(id)?;
        if ids.insert(id.clone()) {
            warnings.push(format!("node `{id}` is not declared, using a generic device"));
            diagram.nodes.push(Node {
                id: id.clone(),
                kind_name: "device".to_owned(),
                description: None,
                properties: BTreeMap::new(),
            });
        }
    }
    Ok(warnings)
}

fn check_id(id: &str) -> Result<()> {
    if id.is_empty() || id.contains('.') {
        let message = format!("`{id}` is not a node id; ids are not empty and contain no `.`");
        return Err(Error::Invalid(message));
    }
    Ok(())
}
