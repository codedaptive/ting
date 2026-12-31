// codechi:test rit
//! The bare CFML call filter on its own (fork `name-matcher.ts:14558,14590`).

use super::cfml_exact_name_filter::cfml_exact_name_filter;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn call(name: &str, language: Language) -> ::resolve_base::types::UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), "Main.cfc", language, 2)
}

#[test]
fn applies_to_a_bare_cfml_or_cfscript_call_only() {
    let ctx = MemoryContext::default();
    for name in ["init", "_x", "now2"] {
        for language in [Language::Cfml, Language::Cfscript] {
            assert!(cfml_exact_name_filter(&call(name, language), &ctx, &ExactNameMemo::default()).is_some(), "{name} {language:?}");
        }
    }
    for name in ["svc.init", "1x", "$x", "", "é"] {
        assert!(cfml_exact_name_filter(&call(name, Language::Cfml), &ctx, &ExactNameMemo::default()).is_none(), "{name}");
    }
    assert!(cfml_exact_name_filter(&call("init", Language::Java), &ctx, &ExactNameMemo::default()).is_none());
    let reference = uref("caller", "init", EdgeKind::References.into(), "Main.cfc", Language::Cfml, 2);
    assert!(cfml_exact_name_filter(&reference, &ctx, &ExactNameMemo::default()).is_none());
}

/// Only a method out of the caller's component chain is dropped; a function or class of the name elsewhere stays.
#[test]
fn drops_only_methods_out_of_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Main.cfc", "<cfcomponent>\n<cfset x = init()>\n</cfcomponent>\n");
    let r = call("init", Language::Cfml);
    let memo = ExactNameMemo::default();
    let admits = cfml_exact_name_filter(&r, &ctx, &memo).unwrap_or_else(|| panic!("no CFML filter"));
    let candidate = |kind: NodeKind, file: &str| -> Node { node(file, kind, "init", "init", file, Language::Cfml, 2) };
    let rows = [
        (NodeKind::Method, "Main.cfc", true),
        (NodeKind::Method, "Other.cfc", false),
        (NodeKind::Function, "Other.cfc", true),
        (NodeKind::Class, "Other.cfc", true),
    ];
    for (kind, file, expected) in rows {
        assert_eq!(admits(&candidate(kind, file)), expected, "{kind:?} in {file}");
    }
}
