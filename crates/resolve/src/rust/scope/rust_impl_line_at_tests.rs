// codechi:test rit
use super::rust_impl_line_at::rust_impl_line_at;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn the_nearest_header_above() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "struct S;\npub(crate) unsafe impl Tr for S {\n    fn f() {}\n}\ntrait T {\n    type X;\n}\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert_eq!(rust_impl_line_at("a.rs", 3, cx), 2);
    assert_eq!(rust_impl_line_at("a.rs", 6, cx), 5);
    assert_eq!(rust_impl_line_at("a.rs", 1, cx), 0);
    assert_eq!(rust_impl_line_at("b.rs", 4, cx), 0);
}
