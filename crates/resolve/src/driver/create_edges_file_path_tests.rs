// codechi:test rit
//! Hand-made nodes and references in a `MemoryContext` exercise file-path matching through `resolve_one` and
//! `create_edges`, including the JS import strategy. The fork's matcher is in name-matcher.ts:63-126 and strategy 0
//! is at :32850-32853. Extractor-driven cases are covered by integration tests.

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind};
use serde_json::json;

fn node(kind: NodeKind, name: &str, qualified: &str, path: &str, language: Language) -> Node {
    Node {
        id: format!("{}:{qualified}", kind.as_str()),
        kind,
        name: name.into(),
        qualified_name: qualified.into(),
        file_path: path.into(),
        language,
        start_line: 1,
        end_line: 1,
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

fn file(path: &str, language: Language) -> Node {
    node(NodeKind::File, path.rsplit('/').next().unwrap(), path, path, language)
}

fn edges(from: &Node, reference: &str, files: &[(&str, &str)], nodes: &[Node]) -> Vec<Edge> {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for node in nodes {
        ctx.add_node(node.clone());
    }
    let reference = UnresolvedRef {
        from_node_id: from.id.clone(),
        reference_name: reference.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Imports),
        line: 1,
        column: 0,
        file_path: from.file_path.clone(),
        language: from.language,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    let imports = JsImportResolver::default();
    let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
    let resolved: Vec<_> = resolver.resolve_one(&reference).into_iter().collect();
    resolver.create_edges(&resolved)
}

// Without strategy 0 the edge's target, resolvedBy or confidence differs, and the assertions fail.
#[test]
fn zut_js_path_import_targets_file_not_class() {
    let from = file("DashboardAssets/app.js", Language::Javascript);
    let target = file("DashboardAssets/OrbitControls.js", Language::Javascript);
    let class = node(NodeKind::Class, "OrbitControls", "OrbitControls", "DashboardAssets/OrbitControls.js", Language::Javascript);
    let edges = edges(&from, "/OrbitControls.js", &[
        ("DashboardAssets/app.js", "import '/OrbitControls.js';\n"),
        ("DashboardAssets/OrbitControls.js", "export class OrbitControls {}\n"),
    ], &[from.clone(), target, class]);
    assert_eq!(edges.len(), 1);
    assert_eq!((&*edges[0].source, &*edges[0].target, edges[0].kind),
        ("file:DashboardAssets/app.js", "file:DashboardAssets/OrbitControls.js", EdgeKind::Imports));
    let metadata = edges[0].metadata.as_ref().unwrap();
    assert_eq!(metadata.get("resolvedBy"), Some(&json!("file-path")));
    assert_eq!(metadata.get("confidence"), Some(&json!(0.85)));
}

// Matching by basename despite multiple non-suffix candidates would create an edge to a decoy.
#[test]
fn zut_non_suffix_near_miss_does_not_match() {
    let from = file("DashboardAssets/app.js", Language::Javascript);
    let edges = edges(&from, "/lib/Orbit.js", &[
        ("DashboardAssets/app.js", "import '/lib/Orbit.js';\n"),
        ("vendor/Orbit.js", "export {};\n"),
        ("other/Orbit.js", "export {};\n"),
    ], &[from.clone(), file("vendor/Orbit.js", Language::Javascript), file("other/Orbit.js", Language::Javascript)]);
    assert!(edges.is_empty(), "unexpected edges: {edges:?}");
}

// Choosing the first basename match instead of the nearest header would target the Pods decoy.
#[test]
fn zut_objc_import_prefers_same_directory_header() {
    let from = file("App/Views/ViewController.m", Language::Objc);
    let edges = edges(&from, "X.h", &[
        ("App/Views/ViewController.m", "#import \"X.h\"\n"),
        ("Pods/Vendor/X.h", ""),
        ("App/Views/X.h", ""),
    ], &[from.clone(), file("Pods/Vendor/X.h", Language::Objc), file("App/Views/X.h", Language::Objc)]);
    assert_eq!(edges.len(), 1);
    assert_eq!((&*edges[0].source, &*edges[0].target, edges[0].kind),
        ("file:App/Views/ViewController.m", "file:App/Views/X.h", EdgeKind::Imports));
}
