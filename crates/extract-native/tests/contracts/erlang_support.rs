//! Helpers for the Erlang tests: a module extracted through the language walker, and the reads the
//! fork's assertions make on its nodes and unresolved references.

use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

pub const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
pub const REFERENCES: ReferenceKind = ReferenceKind::Edge(EdgeKind::References);
pub const IMPORTS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Imports);
pub const IMPLEMENTS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Implements);

/// `source`, the text of `path`, extracted as Erlang through the language walker.
pub fn extract_erlang(path: &str, source: &str) -> ExtractionResult {
    let walker = extract_erlang::erlang::ErlangExtractor::default();
    extract_base::tree_sitter::extract_tree_sitter_timed(
        path, source, &walker, &extract_base::ExtractCancel::new(),
    ).expect("Erlang extraction")
}

/// The reference names of `kind`, in the order the walker emitted them.
pub fn names(result: &ExtractionResult, kind: ReferenceKind) -> Vec<&str> {
    result.unresolved_references.iter().filter(|r| r.reference_kind == kind).map(|r| r.reference_name.as_str()).collect()
}

/// The first node of `kind` named `name`.
pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> Option<&'a Node> {
    result.nodes.iter().find(|n| n.kind == kind && n.name == name)
}

/// The node whose qualified name is `qualified` (`mod::f/2`).
pub fn qualified<'a>(result: &'a ExtractionResult, qualified: &str) -> Option<&'a Node> {
    result.nodes.iter().find(|n| n.qualified_name == qualified)
}

/// The references emitted from the node with id `from`.
pub fn from_node<'a>(result: &'a ExtractionResult, from: Option<&str>) -> Vec<&'a UnresolvedReference> {
    result.unresolved_references.iter().filter(|r| Some(r.from_node_id.as_str()) == from).collect()
}
