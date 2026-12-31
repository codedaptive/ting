// codechi:test rit
use super::rust_alias_impl_methods;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn only_inherent_methods_on_an_alias_of_the_requested_type_are_found() {
    let src =
        "pub struct Value;\npub type Alias = Value;\nimpl Alias {\n pub fn get(&self) {}\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let methods = rust_alias_impl_methods("Value", "get", cx);
    assert_eq!(methods.len(), 1);
    assert_eq!(methods[0].qualified_name, "Alias::get");
    assert!(rust_alias_impl_methods("Unrelated", "get", cx).is_empty());
}
