// codechi:test rit
use super::rust_trait_impl_header::rust_trait_impl_header;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn the_trait_impl_a_method_sits_in_read_across_lines() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "impl<T> Listener // the trait\n    for Ready<T>\n{\n    type Io = u8;\n}\nimpl Ready<u8> {\n    fn own() {}\n}\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let io = node("io", NodeKind::TypeAlias, "Io", "Ready::Io", "a.rs", Language::Rust, 4);
    let h = rust_trait_impl_header(&io, cx).expect("trait impl");
    assert_eq!((h.trait_name.as_str(), h.self_ty.as_str()), ("Listener", "Ready"));
    let own = node("own", NodeKind::Method, "own", "Ready::own", "a.rs", Language::Rust, 7);
    assert_eq!(rust_trait_impl_header(&own, cx), None);
}
