//! Fixtures for the graph unit tests: nodes, edges and files with the fields a test does not care about filled in,
//! and the hand-built graphs of the fork's test projects: `graph_fixture` (`__tests__/graph.test.ts`; its rows,
//! `graph_fixture_rows`, for other readers), `hierarchy_fixture` and `stub_fan` (`__tests__/type-hierarchy.test.ts`);
//! and `FakeLookupHost`, a symbol lookup host.

mod fake_lookup_host;
mod graph_fixture;
mod hierarchy_fixture;
pub(crate) use fake_lookup_host::FakeLookupHost;
pub(crate) use graph_fixture::graph_fixture;
pub(crate) use graph_fixture::graph_fixture_rows;
pub(crate) use hierarchy_fixture::hierarchy_fixture;
pub(crate) use hierarchy_fixture::stub_fan;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Provenance;

/// A node with default flags; `start_line` is the only position a test sets.
pub(crate) fn node(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified_name: &str,
    file_path: &str,
    language: Language,
    start_line: u32,
) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: qualified_name.into(),
        file_path: file_path.into(),
        language,
        start_line,
        end_line: start_line + 10,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

/// The fork's `tNode`: name and qualified name are the id, the file `src/<id>.ts`, line 1.
pub(crate) fn t_node(id: &str, kind: NodeKind) -> Node {
    node(
        id,
        kind,
        id,
        id,
        &format!("src/{id}.ts"),
        Language::Typescript,
        1,
    )
}

/// An edge with no metadata, column or provenance.
pub(crate) fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line,
        column: None,
        provenance: None,
    }
}

/// A heuristic (synthesized) edge carrying `metadata`.
pub(crate) fn synthesized_edge(
    source: &str,
    target: &str,
    kind: EdgeKind,
    metadata: serde_json::Value,
) -> Edge {
    Edge {
        provenance: Some(Provenance::Heuristic),
        metadata: metadata.as_object().cloned(),
        ..edge(source, target, kind, None)
    }
}

/// A tracked file in `language`.
pub(crate) fn file(path: &str, language: Language) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: String::new(),
        language,
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        test_level: None,
        generated: None,
        reads_env: None,
    }
}
