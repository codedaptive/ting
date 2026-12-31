// codechi:test rit
use crate::driver::go::{is_go_bare_name, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn chained_call_tail_is_not_bare() {
    // Fork name-matcher.ts:4472-4493,4539-4563.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "func run() { x.Get().Value() }\n");
    let mut r = uref("caller", "Value", EdgeKind::Calls.into(), "mux.go", Language::Go, 1);
    r.column = 21;
    assert!(!is_go_bare_name(&r, &ctx, &GoMemo::default()));
}

#[test]
fn call_after_return_is_bare() {
    // Fork name-matcher.ts:4539-4563,4582-4585.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "func run() { return Value() }\n");
    let mut r = uref("caller", "Value", EdgeKind::Calls.into(), "mux.go", Language::Go, 1);
    r.column = 20;
    assert!(is_go_bare_name(&r, &ctx, &GoMemo::default()));
}

#[test]
fn parenthesized_pointer_conversion_is_bare() {
    // Fork name-matcher.ts:4481-4483.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "func run() { (*Value)(x) }\n");
    let mut r = uref("caller", "Value", EdgeKind::Calls.into(), "mux.go", Language::Go, 1);
    r.column = 13;
    assert!(is_go_bare_name(&r, &ctx, &GoMemo::default()));
}
