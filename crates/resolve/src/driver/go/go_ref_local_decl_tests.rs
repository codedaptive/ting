// codechi:test rit
use super::{go_ref_local_decl, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

const SRC: &str = "package p\nfunc f(cfg *config.Options) {\n cfg.Load()\n}\nfunc g() { cfg.Load() }\n";

#[test]
fn a_parameter_is_bound_in_its_function_body_with_its_written_type() {
    // Fork name-matcher.ts:3359-3363; a parameter's type as written.
    let mut ctx = MemoryContext::default();
    ctx.add_file("p.go", SRC);
    let mut r = uref("f", "cfg.Load", EdgeKind::Calls.into(), "p.go", Language::Go, 3);
    r.column = 1;
    let decl = go_ref_local_decl("cfg", &r, &ctx, &GoMemo::default());
    assert_eq!(decl.and_then(|d| d.type_).as_deref(), Some("*config.Options"));
}

#[test]
fn another_function_does_not_see_the_parameter() {
    // Fork name-matcher.ts:3365-3372: only scopes holding the position count.
    let mut ctx = MemoryContext::default();
    ctx.add_file("p.go", SRC);
    let mut r = uref("g", "cfg.Load", EdgeKind::Calls.into(), "p.go", Language::Go, 5);
    r.column = 11;
    assert!(go_ref_local_decl("cfg", &r, &ctx, &GoMemo::default()).is_none());
}
