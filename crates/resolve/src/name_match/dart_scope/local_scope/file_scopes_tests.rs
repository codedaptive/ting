// codechi:test rit
//! `file_scopes` reads a file's bindings once per memo.

use super::file_scopes::file_scopes;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

// Fork dart-local-scope.ts:108-120: the scopes are kept, even after the file's text is read anew.
#[test]
fn zit_scopes_are_kept_for_the_memo() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.dart", "void f(int a) {}");
    let memo = ExactNameMemo::default();
    assert!(file_scopes("main.dart", &ctx, &memo).unwrap().names.contains_key("a"));
    ctx.add_file("main.dart", "void f(int b) {}");
    memo.files.lock().unwrap().clear();
    let kept = file_scopes("main.dart", &ctx, &memo).unwrap();
    assert!(kept.names.contains_key("a") && !kept.names.contains_key("b"));
}

// Fork dart-local-scope.ts:116-118: an unreadable file has no scopes, and stays so.
#[test]
fn zit_unreadable_file_has_none() {
    let mut ctx = MemoryContext::default();
    let memo = ExactNameMemo::default();
    assert!(file_scopes("missing.dart", &ctx, &memo).is_none());
    ctx.add_file("missing.dart", "void f(int a) {}");
    memo.files.lock().unwrap().clear();
    assert!(file_scopes("missing.dart", &ctx, &memo).is_none());
}
