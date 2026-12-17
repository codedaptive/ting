//! Path-like references resolve to file nodes, with exact and suffix matches ranked first.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_qualified::match_by_file_path;

fn file(id: &str, name: &str, qualified: &str, path: &str, language: Language) -> Node {
    node(id, NodeKind::File, name, qualified, path, language, 1)
}

fn result(name: &str, from: &str, language: Language, nodes: Vec<Node>) -> Option<(String, f64, ResolvedBy)> {
    let reference = uref("caller", name, EdgeKind::Calls.into(), from, language, 1);
    match_by_file_path(&reference, &context_of(nodes))
        .map(|r| (r.target_node_id, r.confidence, r.resolved_by))
}

#[test]
fn a_slash_prefixed_suffix_selects_a_file_not_a_variable() {
    let nodes = vec![
        node("variable", NodeKind::Variable, "OrbitControls.js", "/OrbitControls.js", "/OrbitControls.js", Language::Javascript, 1),
        file("orbit", "OrbitControls.js", "DashboardAssets/OrbitControls.js", "DashboardAssets/OrbitControls.js", Language::Javascript),
    ];
    assert_eq!(result("/OrbitControls.js", "DashboardAssets/app.js", Language::Javascript, nodes), Some(("orbit".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn multiple_basename_matches_without_a_suffix_are_ambiguous() {
    let nodes = vec![
        file("src", "OrbitControls.js", "src/OrbitControls.js", "src/OrbitControls.js", Language::Javascript),
        file("vendor", "OrbitControls.js", "vendor/OrbitControls.js", "vendor/OrbitControls.js", Language::Javascript),
    ];
    assert_eq!(result("examples/OrbitControls.js", "app.js", Language::Javascript, nodes), None);
}

#[test]
fn a_single_basename_without_a_suffix_has_lower_confidence() {
    let nodes = vec![file("src", "OrbitControls.js", "src/OrbitControls.js", "src/OrbitControls.js", Language::Javascript)];
    assert_eq!(result("examples/OrbitControls.js", "app.js", Language::Javascript, nodes), Some(("src".into(), 0.7, ResolvedBy::FilePath)));
}

#[test]
fn an_exact_file_path_beats_an_earlier_suffix() {
    let nodes = vec![
        file("suffix", "drawer-menu.liquid", "theme/snippets/drawer-menu.liquid", "theme/snippets/drawer-menu.liquid", Language::Javascript),
        file("exact", "drawer-menu.liquid", "other-qualified", "snippets/drawer-menu.liquid", Language::Javascript),
    ];
    assert_eq!(result("snippets/drawer-menu.liquid", "app.js", Language::Javascript, nodes), Some(("exact".into(), 0.95, ResolvedBy::FilePath)));
}

#[test]
fn the_closer_suffix_wins() {
    let nodes = vec![
        file("apple", "RNCAsyncStorage.h", "apple/RNCAsyncStorage.h", "apple/RNCAsyncStorage.h", Language::C),
        file("windows", "RNCAsyncStorage.h", "windows/code/RNCAsyncStorage.h", "windows/code/RNCAsyncStorage.h", Language::Cpp),
    ];
    assert_eq!(result("RNCAsyncStorage.h", "windows/code/a.cpp", Language::Cpp, nodes), Some(("windows".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn the_same_language_family_breaks_equal_proximity() {
    let nodes = vec![
        file("python", "Foo.h", "other/Foo.h", "other/Foo.h", Language::Python),
        file("cpp", "Foo.h", "different/Foo.h", "different/Foo.h", Language::Cpp),
    ];
    assert_eq!(result("Foo.h", "src/main.c", Language::C, nodes), Some(("cpp".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn a_matching_non_file_alone_does_not_resolve() {
    let nodes = vec![node("decoy", NodeKind::Variable, "Foo.h", "Foo.h", "Foo.h", Language::C, 1)];
    assert_eq!(result("Foo.h", "main.c", Language::C, nodes), None);
}
