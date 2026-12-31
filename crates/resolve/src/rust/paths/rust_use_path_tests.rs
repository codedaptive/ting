// codechi:test rit
//! Sibling unit tests of `rust_use_path`: the written path a name is bound to by a `use`. A renamed use binds its new name
//! only, a grouped use binds each leaf, a glob binds no name, and a function-local `use` shadows the module's inside its
//! block only.

use super::rust_use_path::rust_use_path;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

/// `take` is bound at module level to `util::take`; inside `f` it is bound to `models::take` for the call.
const SRC: &str = "use crate::util::take;\nuse crate::util::other as renamed;\nuse crate::util::{first, second};\nfn f() {\n    use crate::models::take;\n    take();\n}\n";

fn path_of(src: &str, name: &str, at: Option<usize>) -> Option<Vec<String>> {
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    rust_use_path(name, "src/lib.rs", at, cx)
}

fn path(parts: &[&str]) -> Option<Vec<String>> {
    Some(parts.iter().map(|p| p.to_string()).collect())
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_level_use_binds_its_full_path() {
    assert_eq!(path_of(SRC, "take", None), path(&["crate", "util", "take"]));
}

/// Enhanced control (function-local shadow): inside the function's block the local `use` is the binding, and outside it
/// the module's is.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_function_local_use_shadows_the_module_only_inside_its_block() {
    let inside = SRC.find("take();").expect("the call is written");
    assert_eq!(
        path_of(SRC, "take", Some(inside)),
        path(&["crate", "models", "take"])
    );
    assert_eq!(path_of(SRC, "take", None), path(&["crate", "util", "take"]));
}

/// Enhanced control (renamed use): `other as renamed` binds `renamed`, so the original name binds nothing.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_renamed_use_binds_its_new_name_and_not_the_original() {
    assert_eq!(
        path_of(SRC, "renamed", None),
        path(&["crate", "util", "other"])
    );
    assert_eq!(path_of(SRC, "other", None), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_grouped_use_binds_each_leaf() {
    assert_eq!(
        path_of(SRC, "second", None),
        path(&["crate", "util", "second"])
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_glob_use_binds_no_name() {
    assert_eq!(
        path_of("use crate::util::*;\nfn f() {}\n", "take", None),
        None
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_no_use_binds_has_no_path() {
    assert_eq!(path_of(SRC, "missing", None), None);
}

/// Same-scope duplicates: two file-level `use`s of one name, each under its own cfg, bind it in discovery
/// order. The fork's `rustUsePath` replaces a binding only with a strictly deeper block, so the first one written wins.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_cfg_duplicate_file_level_use_the_first_discovered_wins() {
    let src = "#[cfg(a)]\nuse crate::a::Item;\n#[cfg(not(a))]\nuse crate::b::Item;\nfn f() {}\n";
    assert_eq!(path_of(src, "Item", None), path(&["crate", "a", "Item"]));
}

/// Same-scope duplicates in one block: two `use`s of one name in the same function body, the first written
/// wins, as in the fork.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_duplicate_use_in_one_block_the_first_discovered_wins() {
    let src = "fn g() {\n    use crate::x::Item;\n    use crate::y::Item;\n    let _last = 0;\n}\n";
    let inside = src.find("let _last").expect("the body is written");
    assert_eq!(
        path_of(src, "Item", Some(inside)),
        path(&["crate", "x", "Item"])
    );
}

/// Control (inner block): a deeper block's `use` still shadows the file-level one inside its block only.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_an_inner_block_use_still_shadows_the_file_level_one_control() {
    let src = "use crate::a::Item;\nfn g() {\n    use crate::c::Item;\n    let _last = 0;\n}\n";
    let inside = src.find("let _last").expect("the body is written");
    assert_eq!(
        path_of(src, "Item", Some(inside)),
        path(&["crate", "c", "Item"])
    );
    assert_eq!(path_of(src, "Item", None), path(&["crate", "a", "Item"]));
}

/// Control (repeat): asked twice of one context, the same name gets the same path.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_repeated_lookup_gives_the_same_path_control() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let first = rust_use_path("take", "src/lib.rs", None, cx);
    let second = rust_use_path("take", "src/lib.rs", None, cx);
    assert_eq!(first, path(&["crate", "util", "take"]));
    assert_eq!(first, second);
}
