// codechi:test rit
use super::is_rust_trait_impl_method::is_rust_trait_impl_method;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_method_of_a_trait_impl_but_not_of_an_inherent_one() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "impl Display for S {\n    fn fmt() {}\n}\nimpl S { // for later\n    fn own() {}\n}\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let method = |line| node("m", NodeKind::Method, "m", "S::m", "a.rs", Language::Rust, line);
    assert!(is_rust_trait_impl_method(&method(2), cx));
    assert!(!is_rust_trait_impl_method(&method(5), cx));
    let function = node("f", NodeKind::Function, "f", "f", "a.rs", Language::Rust, 2);
    assert!(!is_rust_trait_impl_method(&function, cx));
}
