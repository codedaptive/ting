// codechi:test rit
use super::{go_local_decl, GoScopes};
use ::resolve_base::context::MemoryContext;
use std::rc::Rc;

#[test]
fn unreadable_file_returns_none() {
    // Fork name-matcher.ts:3413-3414.
    let ctx = MemoryContext::default();
    assert!(GoScopes::default().index(&ctx, "missing.go").is_none());
}

#[test]
fn index_reads_and_blanks_the_file() {
    // Fork name-matcher.ts:3413-3414, 3721-3762.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("f.go", "func f() {\n // fake := f()\n x := f()\n use(x, fake)\n}\n");
    let memo = GoScopes::default();
    let index = memo.index(&ctx, "f.go").unwrap();
    assert!(go_local_decl(&index, "fake", 4, 1).is_none());
    assert!(go_local_decl(&index, "x", 4, 1).is_some());
}

#[test]
fn repeated_index_reuses_the_cached_index() {
    // Fork name-matcher.ts:3409-3412.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("f.go", "func f() {}\n");
    let memo = GoScopes::default();
    let first = memo.index(&ctx, "f.go").unwrap();
    let second = memo.index(&ctx, "f.go").unwrap();
    assert!(Rc::ptr_eq(&first, &second));
}

#[test]
fn sixty_fifth_file_evicts_the_oldest_entry() {
    // Fork name-matcher.ts:3415-3417.
    let mut ctx = MemoryContext::default();
    for n in 0..65 {
        ctx.add_disk_file(&format!("{n}.go"), "func f() {}\n");
    }
    let memo = GoScopes::default();
    let first = memo.index(&ctx, "0.go").unwrap();
    for n in 1..64 {
        memo.index(&ctx, &format!("{n}.go")).unwrap();
    }
    let recent = memo.index(&ctx, "63.go").unwrap();
    memo.index(&ctx, "64.go").unwrap();
    assert!(Rc::ptr_eq(&recent, &memo.index(&ctx, "63.go").unwrap()));
    assert!(!Rc::ptr_eq(&first, &memo.index(&ctx, "0.go").unwrap()));
}
