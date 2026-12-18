// codechi:test rit
use super::{rust_generic_bounds, RustWrittenType};
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn function_and_impl_bounds_are_read_at_the_written_site() {
    let src = "struct Holder<T>(T);\nimpl<T: Store> Holder<T> {\n fn run<U>(&self, v: U) where U: Read { here(); }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let written = RustWrittenType {
        file: "src/lib.rs".into(),
        at: src.find("here()").unwrap(),
        ..Default::default()
    };
    assert_eq!(
        rust_generic_bounds("T", &written, cx),
        Some(vec!["Store".into()])
    );
    assert_eq!(
        rust_generic_bounds("U", &written, cx),
        Some(vec!["Read".into()])
    );
    assert!(rust_generic_bounds("Other", &written, cx).is_none());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_declarations_own_generic_is_opaque_even_if_its_declaration_has_a_bound() {
    let ctx = rust_project(&[]);
    let memo = RustMemo::default();
    let written = RustWrittenType {
        generics: Some("T: Store".into()),
        ..Default::default()
    };
    assert_eq!(
        rust_generic_bounds(
            "T",
            &written,
            RustCx {
                ctx: &ctx,
                memo: &memo
            }
        ),
        Some(vec![])
    );
}
