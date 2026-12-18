// codechi:test rit
//! Sibling unit tests of `rust_walked_items`: the declarations a module path reaches. A path to a module the project holds
//! gives the items it declares under the last segment (an empty answer when none), and a module the project does not hold
//! gives no answer at all.

use super::rust_walked_items::rust_walked_items;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

const LIB: &str = "pub mod util;\n";
const UTIL: &str = "pub fn take() {}\npub fn other() {}\n";

fn names(path: &[&str]) -> Option<Vec<String>> {
    let ctx = rust_project(&[("src/lib.rs", LIB), ("src/util.rs", UTIL)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let path: Vec<String> = path.iter().map(|p| p.to_string()).collect();
    rust_walked_items(&path, "src/lib.rs", 0, cx)
        .map(|items| items.into_iter().map(|n| n.name).collect())
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_path_reaches_the_items_it_names() {
    assert_eq!(
        names(&["crate", "util", "take"]),
        Some(vec!["take".to_string()])
    );
}

/// Enhanced control (authoritative empty): the module exists and declares no `missing`, which is an empty answer, not none.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_that_declares_no_such_item_gives_an_empty_answer() {
    assert_eq!(names(&["crate", "util", "missing"]), Some(vec![]));
}

/// Enhanced control (no module): a segment the project holds no module for gives no answer at all.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_the_project_does_not_hold_gives_no_answer() {
    assert_eq!(names(&["crate", "nosuch", "take"]), None);
}
