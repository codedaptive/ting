// codechi:test rit
use super::rust_derived_names;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn only_attached_attributes_are_read_and_multiple_derives_are_kept() {
    let ctx = rust_project(&[(
        "src/lib.rs",
        "#[derive(A)]\n#[other]\n#[derive(crate::B)]\npub struct First;\npub struct Second;\n",
    )]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert_eq!(
        rust_derived_names(&declared(&ctx, "src/lib.rs", "First"), cx),
        ["A", "B"]
    );
    assert!(rust_derived_names(&declared(&ctx, "src/lib.rs", "Second"), cx).is_empty());
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_distinct_owners_and_derive_word_boundaries() {
        let ctx = rust_project(&[("src/lib.rs", "#[notderive(Wrong)] #[derive(Alpha)]\nstruct First;\n#[derive(Beta)]\nstruct Second;\n")]);
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        assert_eq!(rust_derived_names(&declared(&ctx, "src/lib.rs", "First"), cx), ["Alpha"]);
        assert_eq!(rust_derived_names(&declared(&ctx, "src/lib.rs", "Second"), cx), ["Beta"]);
    }
}
