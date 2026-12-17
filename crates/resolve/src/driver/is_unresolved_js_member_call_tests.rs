// codechi:test rit
//! `is_unresolved_js_member_call` and `is_chain_call`: the shapes the import strategy must not see.

use super::is_chain_call::is_chain_call;
use super::is_unresolved_js_member_call::is_unresolved_js_member_call;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn call(name: &str, language: Language) -> ::resolve_base::types::UnresolvedRef {
    uref("f", name, EdgeKind::Calls.into(), "a.ts", language, 1)
}

#[test]
fn three_identifiers_of_a_script_call_are_an_untyped_member_chain() {
    let ts = Language::Typescript;
    assert!(is_unresolved_js_member_call(&call("a.b.c", ts)));
    assert!(is_unresolved_js_member_call(&call(
        "$a.b_1.c.d",
        Language::Jsx
    )));
    for name in [
        "a.b",
        "a",
        "this.a.b",
        "window.a.b",
        "a.b().c",
        "a..b",
        "a.b.1c",
    ] {
        assert!(!is_unresolved_js_member_call(&call(name, ts)), "{name}");
    }
}

#[test]
fn only_script_calls_count_and_components_keep_resolving_them() {
    assert!(!is_unresolved_js_member_call(&call(
        "a.b.c",
        Language::Svelte
    )));
    assert!(!is_unresolved_js_member_call(&call(
        "a.b.c",
        Language::Python
    )));
    let read = uref(
        "f",
        "a.b.c",
        EdgeKind::References.into(),
        "a.ts",
        Language::Typescript,
        1,
    );
    assert!(!is_unresolved_js_member_call(&read));
}

#[test]
fn a_call_on_a_call_result_is_a_chain_in_script_and_python() {
    assert!(is_chain_call(&call(
        "useStore.getState().reset",
        Language::Typescript
    )));
    assert!(is_chain_call(&call("make().go", Language::Python)));
    for name in ["useStore.reset", "make()", "make().", "().go", "a().b.c"] {
        assert!(!is_chain_call(&call(name, Language::Typescript)), "{name}");
    }
    assert!(!is_chain_call(&call("make().go", Language::Go)));
}
