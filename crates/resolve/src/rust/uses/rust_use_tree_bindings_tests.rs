// codechi:test zut
use super::rust_use_tree_bindings::rust_use_tree_bindings;

fn bindings(tree: &str) -> Vec<(String, Option<String>)> {
    rust_use_tree_bindings(tree).into_iter().map(|(segs, local)| (segs.join("::"), local)).collect()
}

fn named(path: &str, local: &str) -> (String, Option<String>) {
    (path.to_string(), Some(local.to_string()))
}

#[test]
fn a_tree_binds_each_leaf_by_its_path_and_globs_its_modules() {
    assert_eq!(
        bindings("crate::sync::{watch::{self, Receiver as Rx}, *}"),
        [
            named("crate::sync::watch", "watch"),
            named("crate::sync::watch::Receiver", "Rx"),
            ("crate::sync".to_string(), None),
        ]
    );
}

#[test]
fn raw_identifiers_macro_paths_and_underscore_aliases() {
    assert_eq!(bindings("crate::r#type::Kind"), [named("crate::type::Kind", "Kind")]);
    assert_eq!(bindings("$crate::x"), [named("$crate::x", "x")]);
    assert!(bindings("std::io::Write as _").is_empty());
    assert_eq!(bindings("::serde::Deserialize"), [named("serde::Deserialize", "Deserialize")]);
}
