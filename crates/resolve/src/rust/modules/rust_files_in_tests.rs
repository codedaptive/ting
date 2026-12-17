// codechi:test rit
use super::rust_files_in::rust_files_in;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

// fork 4fdda779 name-matcher.ts:10192-10208
#[test]
fn zut_only_direct_rust_files_belong_to_the_directory() {
    let mut ctx = MemoryContext::default();
    for file in ["root.rs", "root.txt", "src/a.rs", "src/b.rs", "src/c.txt", "src/deep/d.rs"] {
        ctx.add_file(file, "");
    }
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert_eq!(rust_files_in("", cx).as_ref(), &["root.rs".to_string()]);
    assert_eq!(rust_files_in("src", cx).as_ref(), &["src/a.rs".to_string(), "src/b.rs".to_string()]);
    assert!(rust_files_in("missing", cx).is_empty());
}
