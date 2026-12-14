use super::*;

pub(super) fn owner<T>(p: &Project, f: impl FnOnce(&IndexedProject) -> T) -> T {
    let project = IndexedProject::open(&p.repo()).unwrap();
    let answer = f(&project);
    project.close().unwrap();
    answer
}

/// The one definition named `name` in `path`.
pub(super) fn def(p: &Project, name: &str, path: &str) -> Node {
    owner(p, |project| SymbolLookupHost::nodes_by_name(&graph_lookup::ProjectLookup(project), name))
        .into_iter()
        .find(|n| n.file_path == path)
        .unwrap_or_else(|| panic!("no {name} in {path}"))
}

/// The owner's call-site rows and their edges, or impact nodes and edges at `depth`, from `node`.
pub(super) fn reached(p: &Project, command: &str, node: &Node, depth: u32) -> (Vec<Node>, Vec<Edge>) {
    owner(p, |project| {
        let walk = GraphTraverser::new(project.graph());
        match command {
            "impact" => {
                let sub = walk.get_impact_radius(&node.id, depth);
                (sub.nodes().to_vec(), sub.edges.clone())
            }
            _ => {
                let direction = if command == "callers" { CallSiteDirection::Callers } else { CallSiteDirection::Callees };
                let rows = walk.get_call_sites(&node.id, direction);
                (rows.iter().map(|row| row.node.clone()).collect(), rows.into_iter().flat_map(|row| row.edges).collect())
            }
        }
    })
}

/// The fork's `cliNode`.
pub(super) fn cli_node(n: &Node) -> Value {
    json!({"name": n.name, "kind": n.kind, "filePath": n.file_path, "startLine": n.start_line})
}

/// `{ id, ...cliNode }`.
pub(super) fn with_id(n: &Node) -> Value {
    json!({"id": n.id, "name": n.name, "kind": n.kind, "filePath": n.file_path, "startLine": n.start_line})
}

/// The fork's `cliDefinition([n]).definition`.
pub(super) fn definition(n: &Node) -> Value {
    json!({"name": n.name, "kind": n.kind, "filePath": n.file_path, "startLine": n.start_line, "id": n.id,
        "qualifiedName": n.qualified_name, "language": n.language})
}

/// The distinct kinds of `edges` whose near end (source for callers, target for callees) is `id`.
pub(super) fn relationships(command: &str, edges: &[Edge], id: &str) -> Value {
    let mut kinds: Vec<Value> = Vec::new();
    for e in edges.iter().filter(|e| if command == "callers" { e.source == id } else { e.target == id }) {
        let kind = serde_json::to_value(&e.kind).unwrap();
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    Value::Array(kinds)
}

pub(super) fn pretty(v: &Value) -> String {
    format!("{}\n", serde_json::to_string_pretty(v).unwrap())
}
