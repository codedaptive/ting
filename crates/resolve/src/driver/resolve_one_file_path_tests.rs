// codechi:test rit
//! A path-like reference through the resolver reaches the file-path strategy.

use super::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn file(id: &str, path: &str, language: Language) -> Node {
    node(id, NodeKind::File, path.rsplit('/').next().unwrap(), path, path, language, 1)
}

fn resolve(nodes: Vec<Node>, source: &str, r: &UnresolvedRef) -> Option<(String, ResolvedBy, f64)> {
    let mut ctx = context_of(nodes.clone());
    for n in &nodes {
        ctx.add_file(&n.file_path, "");
    }
    ctx.add_file(&r.file_path, source);
    let imports = JsImportResolver::new();
    ReferenceResolver::new(&ctx)
        .with_imports(&imports)
        .resolve_one(r)
        .map(|found| (found.target_node_id, found.resolved_by, found.confidence))
}

#[test]
fn zut_js_suffix_import_targets_file_not_class() {
    let r = uref("caller", "/OrbitControls.js", EdgeKind::Imports.into(), "DashboardAssets/app.js", Language::Javascript, 1);
    let nodes = vec![
        file("caller", "DashboardAssets/app.js", Language::Javascript),
        file("target", "DashboardAssets/OrbitControls.js", Language::Javascript),
        node("class", NodeKind::Class, "OrbitControls", "OrbitControls", "DashboardAssets/OrbitControls.js", Language::Javascript, 1),
    ];
    assert_eq!(resolve(nodes, "import '/OrbitControls.js';", &r), Some(("target".into(), ResolvedBy::FilePath, 0.85)));
}

#[test]
fn zut_js_non_suffix_near_miss_does_not_match() {
    let r = uref("caller", "/lib/Orbit.js", EdgeKind::Imports.into(), "app/main.js", Language::Javascript, 1);
    let nodes = vec![
        file("caller", "app/main.js", Language::Javascript),
        file("vendor", "vendor/Orbit.js", Language::Javascript),
        file("other", "other/Orbit.js", Language::Javascript),
    ];
    assert_eq!(resolve(nodes, "import '/lib/Orbit.js';", &r), None);
}

#[test]
fn zut_objc_header_import_picks_closest_suffix() {
    let r = uref("caller", "X.h", EdgeKind::Imports.into(), "App/Views/ViewController.m", Language::Objc, 1);
    let nodes = vec![
        file("caller", "App/Views/ViewController.m", Language::Objc),
        file("vendor", "Pods/Vendor/X.h", Language::Objc),
        file("target", "App/Views/X.h", Language::Objc),
    ];
    assert_eq!(resolve(nodes, "#import \"X.h\"", &r), Some(("target".into(), ResolvedBy::FilePath, 0.85)));
}

#[test]
fn zut_plain_call_picks_function_not_file() {
    let r = uref("caller", "render", EdgeKind::Calls.into(), "app/main.js", Language::Javascript, 1);
    let nodes = vec![
        file("caller", "app/main.js", Language::Javascript),
        file("file", "app/render", Language::Javascript),
        node("function", NodeKind::Function, "render", "render", "app/view.js", Language::Javascript, 1),
    ];
    assert_eq!(resolve(nodes, "render();", &r).map(|found| found.0), Some("function".into()));
}
