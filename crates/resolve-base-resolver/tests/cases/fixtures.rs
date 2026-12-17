//! Fixtures for the import resolver's unit tests: files with their nodes in a `MemoryContext`.

use resolve_context_memory::MemoryContext;
use shared_model::fixtures::node;
use resolve_base_model::test_support::uref;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// A node of a TypeScript file, exported or not.
pub(crate) fn decl(kind: NodeKind, name: &str, path: &str, line: u32, exported: bool) -> Node {
    let mut n = node(
        &format!("{name}@{path}:{line}"),
        kind,
        name,
        name,
        path,
        Language::Typescript,
        line,
    );
    n.is_exported = exported.then_some(true);
    n
}

pub(crate) fn member(
    kind: NodeKind,
    owner: &str,
    name: &str,
    path: &str,
    line: u32,
    exported: bool,
) -> Node {
    let mut n = decl(kind, name, path, line, exported);
    n.qualified_name = format!("{owner}::{name}");
    n.id = format!("{owner}::{name}@{path}:{line}");
    n
}

pub(crate) fn python_decl(
    kind: NodeKind,
    name: &str,
    file: &str,
    line: u32,
    qualified: &str,
) -> Node {
    let mut node = decl(kind, name, file, line, false);
    node.language = Language::Python;
    node.qualified_name = qualified.into();
    node
}

/// A context of indexed files `(path, content)` and the given nodes; every file also gets a `File` node.
pub(crate) fn project(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
        ctx.add_node(decl(NodeKind::File, path, path, 1, false));
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// A Python `imports` reference from `file` to `name` at a 1-based line and a UTF-16 column.
pub(crate) fn python_ref(file: &str, name: &str, line: u32, column: u32) -> UnresolvedRef {
    let mut r = uref(
        "source",
        name,
        ReferenceKind::Edge(EdgeKind::Imports),
        file,
        Language::Python,
        line,
    );
    r.column = column;
    r
}
