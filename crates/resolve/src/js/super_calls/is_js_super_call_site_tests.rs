// codechi:test rit
use super::is_js_super_call_site::is_js_super_call_site;
use ::resolve_base::{context::MemoryContext, test_support::uref};
use ::shared::{EdgeKind, Language};

fn is_super(source: &str, column: u32, language: Language) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("site.js", source);
    let mut r = uref("caller", "run", EdgeKind::Calls.into(), "site.js", language, 1);
    r.column = column;
    is_js_super_call_site(&r, &ctx)
}

// Fork js-super-calls.ts:36-43 examines the call's start and up to two following lines.
#[test]
fn zut_super_call_on_one_line() {
    assert!(is_super("super.run()", 0, Language::Javascript));
}

#[test]
fn zut_super_member_on_next_line() {
    assert!(is_super("super.\n  run()", 0, Language::Javascript));
}

#[test]
fn zut_this_call_after_super_elsewhere_is_not_super() {
    assert!(!is_super("super.other(); this.run()", 15, Language::Javascript));
}

#[test]
fn zut_python_super_is_not_js_super() {
    assert!(!is_super("super.run()", 0, Language::Python));
}
