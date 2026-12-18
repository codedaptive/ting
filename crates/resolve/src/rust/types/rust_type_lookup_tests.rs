// codechi:test rit
//! Sibling unit tests of `rust_type_lookup` (fork `rustTypeLookup`): a std type is outside the project and declared by
//! nothing in it (outside true, undeclared false); a name nothing declares is undeclared, not outside; a project type
//! of the file is found. The `(nodes, outside, undeclared, real)` contract is what the Rust receiver and path rules read.

use super::rust_type_lookup::rust_type_lookup;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const TYPE_USE: ReferenceKind = ReferenceKind::Edge(EdgeKind::References);

/// Enhanced control: with no project node, std `String` is outside the project, not undeclared.
/// This distinction prevents a std-returning receiver chain from falling back to a project namesake.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_type_is_outside_the_project_and_not_undeclared() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("String", TYPE_USE, 17, 4);
    let (nodes, outside, undeclared, real) =
        rust_type_lookup("String", &[], "src/caller.rs", 0, &r, cx);
    assert!(nodes.is_empty(), "{nodes:?}");
    assert_eq!(real, "String");
    assert!(outside, "std String is outside the project");
    assert!(
        !undeclared,
        "std String is declared by std, so it is not undeclared"
    );
}

/// Enhanced control: std `Option` through the same branch (a std-returning chain is not a project fallback either).
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_generic_name_is_outside_and_not_undeclared_with_no_project_node() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("Option", TYPE_USE, 17, 4);
    let (nodes, outside, undeclared, _) =
        rust_type_lookup("Option", &[], "src/caller.rs", 0, &r, cx);
    assert!(nodes.is_empty(), "{nodes:?}");
    assert!(outside);
    assert!(!undeclared);
}

/// Guard: a name no project node declares and std does not know is undeclared, and is not outside the project.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_nothing_declares_is_undeclared_and_not_outside() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("Frobnicate", TYPE_USE, 17, 4);
    let (nodes, outside, undeclared, real) =
        rust_type_lookup("Frobnicate", &[], "src/caller.rs", 0, &r, cx);
    assert!(nodes.is_empty());
    assert_eq!(real, "Frobnicate");
    assert!(!outside);
    assert!(undeclared);
}

/// Guard: a project type declared in the file is found, neither outside nor undeclared.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_project_type_of_the_file_is_found_and_neither_outside_nor_undeclared() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("Thing", TYPE_USE, 17, 4);
    let (nodes, outside, undeclared, _) =
        rust_type_lookup("Thing", &[], "src/caller.rs", 0, &r, cx);
    assert_eq!(nodes.len(), 1, "{nodes:?}");
    assert_eq!(nodes[0].name, "Thing");
    assert!(!outside);
    assert!(!undeclared);
}
