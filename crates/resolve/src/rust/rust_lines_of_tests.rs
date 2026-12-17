// codechi:test rit
use super::rust_lines_of::rust_lines_of;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn a_files_lines_or_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "fn a() {}\r\nfn b() {}\n");
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert_eq!(
        rust_lines_of("a.rs", cx).map(|l| l[1].clone()).as_deref(),
        Some("fn b() {}")
    );
    assert!(rust_lines_of("b.rs", cx).is_none());
}
