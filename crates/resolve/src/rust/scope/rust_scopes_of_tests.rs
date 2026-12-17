// codechi:test rit
use super::rust_scopes_of::rust_scopes_of;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn a_file_is_read_once_and_a_missing_one_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "fn a(x: u8) {}\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let first = rust_scopes_of("a.rs", cx).expect("read");
    assert_eq!(first.fns.len(), 1);
    assert!(std::sync::Arc::ptr_eq(&first, &rust_scopes_of("a.rs", cx).expect("memo")));
    assert!(rust_scopes_of("b.rs", cx).is_none());
}
