use resolve_base_model::context::MemoryContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef};
use resolve_language_fake::call;
use resolve_written_receiver::*;
use shared_model::Language;

#[test]
fn written_receiver_controls_self_matches_only() {
    let r = call("run", Language::Typescript);
    let same = ResolvedRef::new(&r, "caller", 0.9, ResolvedBy::ExactMatch);
    let other = ResolvedRef::new(&r, "other", 0.9, ResolvedBy::ExactMatch);
    let mut ctx = MemoryContext::default();
    assert!(bare_call_receiver(&r, &ctx).is_none());
    assert!(!is_collapsed_self_target(&same, &r, &ctx));
    ctx.add_file("file", "window.run()");
    assert!(is_browser_host_global("window", &r, &ctx));
    assert!(!is_browser_host_global("unknown", &r, &ctx));
    assert_eq!(bare_call_receiver(&r, &ctx).unwrap().receiver, "window");
    assert!(is_collapsed_self_target(&same, &r, &ctx));
    assert!(!is_collapsed_self_target(&other, &r, &ctx));
    assert!(!is_collapsed_self_recursion(&[], &r, &ctx));
    assert!(!is_collapsed_self_recursion(&["make()".into()], &r, &ctx));
    ctx.add_file("file", "this.run()");
    assert_eq!(bare_call_receiver(&r, &ctx).unwrap().receiver, "self");
    assert!(!is_collapsed_self_target(&same, &r, &ctx));
    ctx.add_file("file", "run()");
    assert!(bare_call_receiver(&r, &ctx).is_none());
}

#[test]
fn super_calls_use_the_written_location_and_three_line_window() {
    let mut r = call("run", Language::Typescript);
    let mut ctx = MemoryContext::default();
    assert!(!is_js_super_call_site(&r, &ctx));
    ctx.add_file("file", "super\n.\nrun()");
    for language in [Language::Typescript, Language::Tsx, Language::Javascript, Language::Jsx] {
        r.language = language;
        assert!(is_js_super_call_language(language));
        assert!(is_js_super_call_site(&r, &ctx));
    }
    r.language = Language::Vue;
    assert!(!is_js_super_call_language(r.language));
    assert!(!is_js_super_call_site(&r, &ctx));
    r.language = Language::Typescript;
    for text in ["super\n.\n\nrun()", "super.runner()", "x.super.run()"] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("file", text);
        assert!(!is_js_super_call_site(&r, &ctx));
    }
}
