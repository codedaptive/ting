// codechi:test rit
use super::rust_derived_type_names;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_selected_owner_does_not_borrow_another_declarations_attributes() {
    let src = "#[derive(Shape)]\npub struct A;\npub struct B;\nfn f() { here(); }";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let a = declared(&ctx, "src/lib.rs", "A");
    let b = declared(&ctx, "src/lib.rs", "B");
    assert_eq!(
        rust_derived_type_names(std::slice::from_ref(&a), cx),
        ["Shape"]
    );
    assert!(rust_derived_type_names(std::slice::from_ref(&b), cx).is_empty());
}

/// Two selected owners, or none, give no derive evidence even when one of them derives: the fork needs exactly one.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn several_or_no_selected_owners_give_no_derives() {
    let src = "#[derive(Shape)]\npub struct A;\npub struct B;\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let both = [
        declared(&ctx, "src/lib.rs", "A"),
        declared(&ctx, "src/lib.rs", "B"),
    ];
    assert!(rust_derived_type_names(&both, cx).is_empty());
    assert!(rust_derived_type_names(&[], cx).is_empty());
}
