use shared_model::{EdgeKind, ExtractionResult, Language, NodeKind, ReferenceKind, Severity, Visibility};

fn node(result: &ExtractionResult, kind: NodeKind, name: &str, qualified: &str) {
    assert!(
        result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.qualified_name == qualified),
        "missing {kind:?} {name} ({qualified}): {:?}",
        result.nodes
    );
}

fn reference(result: &ExtractionResult, kind: EdgeKind, name: &str, line: u32, from: &str) {
    assert!(
        result.unresolved_references.iter().any(|r| {
            r.reference_kind == ReferenceKind::Edge(kind)
                && r.reference_name == name
                && r.line == line
                && result.nodes.iter().any(|n| n.id == r.from_node_id && n.qualified_name == from)
        }),
        "missing {kind:?} {name} at {line} from {from}: {:?}",
        result.unresolved_references
    );
}

use extract_cfml::cfml::{extract_cfml, is_bare_script_cfml};

fn walked(path: &str, source: &str) -> ExtractionResult {
    extract_cfml(path, source, Language::Cfml)
}

/// `(kind, qualified name, start line, end line)` of every node, in order.
fn nodes<'e>(extractor: &'e ExtractionResult) -> Vec<(NodeKind, &'e str, u32, u32)> {
    extractor.nodes.iter().map(|n| (n.kind, n.qualified_name.as_str(), n.start_line, n.end_line)).collect()
}

/// `(name, owner's qualified name, line)` of every reference of `kind`, in order.
fn refs<'e>(extractor: &'e ExtractionResult, kind: EdgeKind) -> Vec<(&'e str, &'e str, u32)> {
    let owner = |id: &str| extractor.nodes.iter().find(|n| n.id == id).map_or("?", |n| n.qualified_name.as_str());
    extractor
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), owner(&r.from_node_id), r.line))
        .collect()
}

/// `(source's qualified name, target's qualified name)` of every `contains` edge, in order.
fn contains<'e>(extractor: &'e ExtractionResult) -> Vec<(&'e str, &'e str)> {
    let name = |id: &str| extractor.nodes.iter().find(|n| n.id == id).map_or("?", |n| n.qualified_name.as_str());
    extractor.edges.iter().map(|e| (name(&e.source), name(&e.target))).collect()
}

mod cases;
