//! The project of the fork's `__tests__/type-hierarchy.test.ts` as its index holds it: shapes.ts (Drawable,
//! Shape, Square, Tile with a real override), plugins.ts (Plugin and nine implementations) and clock.go (Clock,
//! satisfied by System and Fixed through synthesized `implements` edges), plus `stub_fan`, the test's `stubGraph`.

use serde_json::json;

use ::shared_model::EdgeKind as E;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind as K;
use graph_memory::InMemoryGraph;

use graph_reader::contracts::rows::edge;
use shared_model::fixtures::node;
use shared_model::{Edge, EdgeKind, Provenance};

/// A heuristic (synthesized) edge carrying `metadata`.
fn synthesized_edge(source: &str, target: &str, kind: EdgeKind, metadata: serde_json::Value) -> Edge {
    Edge {
        provenance: Some(Provenance::Heuristic),
        metadata: metadata.as_object().cloned(),
        ..edge(source, target, kind, None)
    }
}

/// The type-hierarchy.test.ts project. Type ids are their names; member ids are `Type.member`.
pub(crate) fn hierarchy_fixture() -> InMemoryGraph {
    let ts = Language::Typescript;
    let shapes = "src/shapes.ts";
    let mut nodes = vec![
        node("Drawable", K::Interface, "Drawable", "Drawable", shapes, ts, 1),
        node("Drawable.draw", K::Method, "draw", "Drawable::draw", shapes, ts, 2),
        node("Shape", K::Class, "Shape", "Shape", shapes, ts, 5),
        node("Shape.draw", K::Method, "draw", "Shape::draw", shapes, ts, 6),
        node("Shape.area", K::Method, "area", "Shape::area", shapes, ts, 9),
        node("Square", K::Class, "Square", "Square", shapes, ts, 14),
        node("Square.draw", K::Method, "draw", "Square::draw", shapes, ts, 15),
        node("Tile", K::Class, "Tile", "Tile", shapes, ts, 20),
        node("Tile.label", K::Property, "label", "Tile::label", shapes, ts, 21),
        node("Plugin", K::Interface, "Plugin", "Plugin", "src/plugins.ts", ts, 1),
    ];
    let c = |s: &str, t: &str| edge(s, t, E::Contains, None);
    let mut edges = vec![
        c("Drawable", "Drawable.draw"),
        c("Shape", "Shape.draw"),
        c("Shape", "Shape.area"),
        c("Square", "Square.draw"),
        c("Tile", "Tile.label"),
        edge("Shape", "Drawable", E::Implements, Some(5)),
        edge("Square", "Shape", E::Extends, Some(14)),
        edge("Tile", "Square", E::Extends, Some(20)),
    ];
    let plugins = ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India"];
    for (i, name) in plugins.iter().enumerate() {
        let id = format!("{name}Plugin");
        let line = 5 + 4 * i as u32;
        nodes.push(node(&id, K::Class, &id, &id, "src/plugins.ts", ts, line));
        edges.push(edge(&id, "Plugin", E::Implements, Some(line)));
    }
    let go = Language::Go;
    let clock = "src/clock.go";
    nodes.extend([
        node("Clock", K::Interface, "Clock", "Clock", clock, go, 6),
        node("System", K::Struct, "System", "System", clock, go, 11),
        node("Fixed", K::Struct, "Fixed", "Fixed", clock, go, 16),
    ]);
    for (id, line) in [("System", 11), ("Fixed", 16)] {
        let meta = json!({ "synthesizedBy": "go-implements", "registeredAt": format!("{clock}:{line}") });
        edges.push(synthesized_edge(id, "Clock", E::Implements, meta));
    }
    InMemoryGraph::new(nodes, edges, vec![])
}

/// The test's `stubGraph`: class `root` with `child_count` direct subclasses `c<i>` named `Child<i>`.
pub(crate) fn stub_fan(child_count: usize) -> (InMemoryGraph, Node) {
    let ts = Language::Typescript;
    let class = |id: &str, name: &str| node(id, K::Class, name, name, &format!("src/{name}.ts"), ts, 1);
    let root = class("root", "Root");
    let mut nodes = vec![root.clone()];
    let mut edges = Vec::new();
    for i in 0..child_count {
        nodes.push(class(&format!("c{i}"), &format!("Child{i}")));
        edges.push(edge(&format!("c{i}"), "root", E::Extends, None));
    }
    (InMemoryGraph::new(nodes, edges, vec![]), root)
}
