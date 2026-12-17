// codechi:test rit
//! Path-like references resolve to file nodes, with exact and suffix matches ranked first.

use super::match_by_file_path::match_by_file_path;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn file(id: &str, name: &str, qualified: &str, path: &str, language: Language) -> Node {
    node(id, NodeKind::File, name, qualified, path, language, 1)
}

fn result(name: &str, from: &str, language: Language, nodes: Vec<Node>) -> Option<(String, f64, ResolvedBy)> {
    let reference = uref("caller", name, EdgeKind::Calls.into(), from, language, 1);
    match_by_file_path(&reference, &context_of(nodes))
        .map(|r| (r.target_node_id, r.confidence, r.resolved_by))
}

#[test]
fn zut_a_slash_prefixed_suffix_selects_a_file_not_a_variable() {
    let nodes = vec![
        node("variable", NodeKind::Variable, "OrbitControls.js", "/OrbitControls.js", "/OrbitControls.js", Language::Javascript, 1),
        file("orbit", "OrbitControls.js", "DashboardAssets/OrbitControls.js", "DashboardAssets/OrbitControls.js", Language::Javascript),
    ];
    assert_eq!(result("/OrbitControls.js", "DashboardAssets/app.js", Language::Javascript, nodes), Some(("orbit".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_multiple_basename_matches_without_a_suffix_are_ambiguous() {
    let nodes = vec![
        file("src", "OrbitControls.js", "src/OrbitControls.js", "src/OrbitControls.js", Language::Javascript),
        file("vendor", "OrbitControls.js", "vendor/OrbitControls.js", "vendor/OrbitControls.js", Language::Javascript),
    ];
    assert_eq!(result("examples/OrbitControls.js", "app.js", Language::Javascript, nodes), None);
}

#[test]
fn zut_a_single_basename_without_a_suffix_has_lower_confidence() {
    let nodes = vec![file("src", "OrbitControls.js", "src/OrbitControls.js", "src/OrbitControls.js", Language::Javascript)];
    assert_eq!(result("examples/OrbitControls.js", "app.js", Language::Javascript, nodes), Some(("src".into(), 0.7, ResolvedBy::FilePath)));
}

#[test]
fn zut_a_bare_name_without_extension_is_not_a_file_reference() {
    let nodes = vec![file("decoy", "OrbitControls", "OrbitControls", "OrbitControls", Language::Javascript)];
    assert_eq!(result("OrbitControls", "app.js", Language::Javascript, nodes), None);
}

#[test]
fn zut_a_five_character_extension_does_not_pass_the_gate() {
    let nodes = vec![file("decoy", "data.jsonl", "data.jsonl", "data.jsonl", Language::Javascript)];
    assert_eq!(result("data.jsonl", "app.js", Language::Javascript, nodes), None);
}

#[test]
fn zut_a_four_character_extension_passes_the_gate() {
    let nodes = vec![file("json", "data.json", "data.json", "data.json", Language::Javascript)];
    assert_eq!(result("data.json", "app.js", Language::Javascript, nodes), Some(("json".into(), 0.95, ResolvedBy::FilePath)));
}

#[test]
fn zut_a_short_extension_passes_the_gate() {
    let nodes = vec![file("header", "Foo.h", "inc/Foo.h", "inc/Foo.h", Language::C)];
    assert_eq!(result("Foo.h", "src/main.c", Language::C, nodes), Some(("header".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_an_exact_file_path_beats_an_earlier_suffix() {
    let nodes = vec![
        file("suffix", "drawer-menu.liquid", "theme/snippets/drawer-menu.liquid", "theme/snippets/drawer-menu.liquid", Language::Javascript),
        file("exact", "drawer-menu.liquid", "other-qualified", "snippets/drawer-menu.liquid", Language::Javascript),
    ];
    assert_eq!(result("snippets/drawer-menu.liquid", "app.js", Language::Javascript, nodes), Some(("exact".into(), 0.95, ResolvedBy::FilePath)));
}

#[test]
fn zut_an_exact_qualified_name_beats_an_earlier_suffix() {
    let nodes = vec![
        file("suffix", "drawer-menu.liquid", "theme/snippets/drawer-menu.liquid", "theme/snippets/drawer-menu.liquid", Language::Javascript),
        file("exact", "drawer-menu.liquid", "snippets/drawer-menu.liquid", "elsewhere/drawer-menu.liquid", Language::Javascript),
    ];
    assert_eq!(result("snippets/drawer-menu.liquid", "app.js", Language::Javascript, nodes), Some(("exact".into(), 0.95, ResolvedBy::FilePath)));
}

#[test]
fn zut_the_first_exact_match_wins() {
    let nodes = vec![
        file("first", "Foo.h", "Foo.h", "one/Foo.h", Language::C),
        file("second", "Foo.h", "other", "Foo.h", Language::C),
    ];
    assert_eq!(result("Foo.h", "main.c", Language::C, nodes), Some(("first".into(), 0.95, ResolvedBy::FilePath)));
}

#[test]
fn zut_the_closer_suffix_wins() {
    let nodes = vec![
        file("apple", "RNCAsyncStorage.h", "apple/RNCAsyncStorage.h", "apple/RNCAsyncStorage.h", Language::C),
        file("windows", "RNCAsyncStorage.h", "windows/code/RNCAsyncStorage.h", "windows/code/RNCAsyncStorage.h", Language::Cpp),
    ];
    assert_eq!(result("RNCAsyncStorage.h", "windows/code/a.cpp", Language::Cpp, nodes), Some(("windows".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_a_same_directory_suffix_beats_a_higher_language_score() {
    let nodes = vec![
        file("other", "Foo.h", "other/Foo.h", "other/Foo.h", Language::C),
        file("local", "Foo.h", "qualified/Foo.h", "Foo.h", Language::Python),
    ];
    assert_eq!(result("/Foo.h", "main.c", Language::C, nodes), Some(("local".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_objc_same_directory_suffix_beats_an_earlier_equal_score() {
    let nodes = vec![
        file("other", "X.h", "Pods/X.h", "Pods/X.h", Language::Objc),
        file("local", "X.h", "qualified/X.h", "X.h", Language::Objc),
    ];
    assert_eq!(result("/X.h", "main.m", Language::Objc, nodes), Some(("local".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_the_closest_directory_wins_when_no_suffix_is_local() {
    let nodes = vec![
        file("far", "Foo.h", "z/y/Foo.h", "z/y/Foo.h", Language::C),
        file("near", "Foo.h", "a/b/Foo.h", "a/b/Foo.h", Language::C),
    ];
    assert_eq!(result("Foo.h", "a/b/c/x.c", Language::C, nodes), Some(("near".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_the_same_language_family_breaks_equal_proximity() {
    let nodes = vec![
        file("python", "Foo.h", "other/Foo.h", "other/Foo.h", Language::Python),
        file("cpp", "Foo.h", "different/Foo.h", "different/Foo.h", Language::Cpp),
    ];
    assert_eq!(result("Foo.h", "src/main.c", Language::C, nodes), Some(("cpp".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_the_first_suffix_wins_a_full_score_tie() {
    let nodes = vec![
        file("first", "Foo.h", "first/Foo.h", "first/Foo.h", Language::C),
        file("second", "Foo.h", "second/Foo.h", "second/Foo.h", Language::C),
    ];
    assert_eq!(result("Foo.h", "src/main.c", Language::C, nodes), Some(("first".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_a_qualified_name_suffix_matches_even_when_the_file_path_does_not() {
    let nodes = vec![file("qualified", "Foo.h", "prefix/inc/Foo.h", "other/location", Language::C)];
    assert_eq!(result("inc/Foo.h", "main.c", Language::C, nodes), Some(("qualified".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_suffix_matching_is_a_plain_string_suffix_as_in_the_fork() {
    // Fork parity: name-matcher.ts:103-104 uses a plain string suffix.
    let nodes = vec![file("suffix", "Foo.h", "prefixinc/Foo.h", "prefixinc/Foo.h", Language::C)];
    assert_eq!(result("inc/Foo.h", "main.c", Language::C, nodes), Some(("suffix".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_a_matching_non_file_alone_does_not_resolve() {
    let nodes = vec![node("decoy", NodeKind::Variable, "Foo.h", "Foo.h", "Foo.h", Language::C, 1)];
    assert_eq!(result("Foo.h", "main.c", Language::C, nodes), None);
}

#[test]
fn zut_a_trailing_slash_has_no_basename() {
    let nodes = vec![file("decoy", "lib", "lib", "lib", Language::C)];
    assert_eq!(result("lib/", "main.c", Language::C, nodes), None);
}

#[test]
fn zut_objc_header_import_prefers_the_closer_header() {
    let nodes = vec![
        file("far", "X.h", "Pods/Vendor/X.h", "Pods/Vendor/X.h", Language::Objc),
        file("local", "X.h", "App/Views/X.h", "App/Views/X.h", Language::Objc),
    ];
    assert_eq!(result("X.h", "App/Views/ViewController.m", Language::Objc, nodes), Some(("local".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_objc_header_import_prefers_the_closest_nonlocal_directory() {
    let nodes = vec![
        file("far", "X.h", "Pods/Vendor/X.h", "Pods/Vendor/X.h", Language::Objc),
        file("near", "X.h", "App/X.h", "App/X.h", Language::Objc),
    ];
    assert_eq!(result("X.h", "App/Views/ViewController.m", Language::Objc, nodes), Some(("near".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_objc_header_import_ignores_a_non_file_with_the_same_name() {
    let nodes = vec![
        node("class", NodeKind::Class, "X.h", "X.h", "X.h", Language::Objc, 1),
        file("header", "X.h", "Lib/X.h", "Lib/X.h", Language::Objc),
    ];
    assert_eq!(result("X.h", "App/Views/ViewController.m", Language::Objc, nodes), Some(("header".into(), 0.85, ResolvedBy::FilePath)));
}

#[test]
fn zut_objc_extensionless_import_does_not_match_a_file() {
    let nodes = vec![file("decoy", "X", "X", "X", Language::Objc)];
    assert_eq!(result("X", "App/Views/ViewController.m", Language::Objc, nodes), None);
}

#[test]
fn zut_objc_import_with_ambiguous_near_miss_paths_does_not_resolve() {
    let nodes = vec![
        file("other", "X.h", "Other/X.h", "Other/X.h", Language::Objc),
        file("more", "X.h", "More/X.h", "More/X.h", Language::Objc),
    ];
    assert_eq!(result("Sub/X.h", "App/Views/ViewController.m", Language::Objc, nodes), None);
}

#[test]
fn zut_objc_system_import_does_not_resolve_a_matching_non_file() {
    let nodes = vec![node("decoy", NodeKind::Variable, "UIKit.h", "UIKit/UIKit.h", "UIKit/UIKit.h", Language::Objc, 1)];
    assert_eq!(result("UIKit/UIKit.h", "App/Views/ViewController.m", Language::Objc, nodes), None);
}

#[test]
fn zut_objc_system_import_does_not_match_ambiguous_near_miss_paths() {
    let nodes = vec![
        file("extras", "UIKit.h", "UIKitExtras/UIKit.h", "UIKitExtras/UIKit.h", Language::Objc),
        file("other", "UIKit.h", "Other/UIKit.h", "Other/UIKit.h", Language::Objc),
    ];
    assert_eq!(result("UIKit/UIKit.h", "App/Views/ViewController.m", Language::Objc, nodes), None);
}
