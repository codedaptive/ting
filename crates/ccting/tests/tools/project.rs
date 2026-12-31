//! A small Rust project as its index holds it: files containing their symbols, a trait two structs implement and
//! override, calls across files (one call site repeated on two lines, one without a position), an instantiation, a
//! recursive helper, a type reference, an import, and an edge to a node that is not stored.

use ::shared::Edge;
use ::shared::EdgeKind as E;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind as K;
use ::shared::Visibility;

/// A node with its flags as the store reads them back (a flag is stored 1 or 0, so never `None`).
pub fn node(id: &str, kind: K, name: &str, file: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line + 4,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: Some(format!("fn {name}()")),
        visibility: Some(Visibility::Public),
        is_exported: Some(true),
        is_async: Some(false),
        is_static: Some(false),
        is_abstract: Some(kind == K::Trait),
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1,
    }
}

/// An edge at `line`, column 4 when a line is given.
pub fn edge(source: &str, target: &str, kind: E, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line,
        column: line.map(|_| 4),
        provenance: None,
    }
}

/// The record of a Rust file.
pub fn file(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("h-{path}"),
        language: Language::Rust,
        size: 10,
        modified_at: 2,
        indexed_at: 3,
        node_count: 1,
        errors: None,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

/// The project's nodes, edges and file records.
pub fn project() -> (Vec<Node>, Vec<Edge>, Vec<FileRecord>) {
    let paths = [
        "src/lib.rs",
        "src/shape.rs",
        "src/circle.rs",
        "src/square.rs",
        "src/render.rs",
    ];
    let mut nodes: Vec<Node> = paths
        .iter()
        .map(|p| node(&format!("file:{p}"), K::File, p, p, 1))
        .collect();
    nodes.extend([
        node("main", K::Function, "main", "src/lib.rs", 3),
        node("use:render", K::Import, "render", "src/lib.rs", 2),
        node("Shape", K::Trait, "Shape", "src/shape.rs", 1),
        node("Shape::area", K::Method, "area", "src/shape.rs", 2),
        node("Circle", K::Struct, "Circle", "src/circle.rs", 1),
        node("Circle::area", K::Method, "area", "src/circle.rs", 5),
        node("new_circle", K::Function, "new_circle", "src/circle.rs", 9),
        node("Square", K::Struct, "Square", "src/square.rs", 1),
        node("Square::area", K::Method, "area", "src/square.rs", 5),
        node("render", K::Function, "render", "src/render.rs", 1),
        node("draw_all", K::Function, "draw_all", "src/render.rs", 10),
        node("helper", K::Function, "helper", "src/render.rs", 20),
    ]);
    let contains = |s: &str, t: &str| edge(s, t, E::Contains, None);
    let edges = vec![
        contains("file:src/lib.rs", "main"),
        contains("file:src/lib.rs", "use:render"),
        contains("file:src/shape.rs", "Shape"),
        contains("Shape", "Shape::area"),
        contains("file:src/circle.rs", "Circle"),
        contains("Circle", "Circle::area"),
        contains("file:src/circle.rs", "new_circle"),
        contains("file:src/square.rs", "Square"),
        contains("Square", "Square::area"),
        contains("file:src/render.rs", "render"),
        contains("file:src/render.rs", "draw_all"),
        contains("file:src/render.rs", "helper"),
        edge("file:src/lib.rs", "use:render", E::Imports, Some(2)),
        edge("Circle", "Shape", E::Implements, Some(4)),
        edge("Square", "Shape", E::Implements, Some(4)),
        edge("Circle::area", "Shape::area", E::Overrides, Some(5)),
        edge("Square::area", "Shape::area", E::Overrides, Some(5)),
        edge("main", "draw_all", E::Calls, Some(4)),
        edge("main", "new_circle", E::Calls, Some(5)),
        edge("draw_all", "render", E::Calls, Some(12)),
        edge("draw_all", "render", E::Calls, Some(11)),
        edge("draw_all", "helper", E::Calls, None),
        edge("render", "Circle::area", E::Calls, Some(3)),
        edge("render", "Square::area", E::Calls, Some(4)),
        edge("render", "Shape", E::References, Some(1)),
        edge("render", "helper", E::Calls, Some(5)),
        edge("helper", "helper", E::Calls, Some(21)),
        edge("helper", "unstored", E::Calls, Some(22)),
        edge("new_circle", "Circle", E::Instantiates, Some(10)),
        edge("new_circle", "Circle", E::Returns, Some(9)),
    ];
    (nodes, edges, paths.iter().map(|p| file(p)).collect())
}
