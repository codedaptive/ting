// codechi:test rit
//! `match_cfml_component`: which references it decides.

use super::match_cfml_component::match_cfml_component;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn class(file: &str, name: &str) -> Node {
    let qualified = format!("{file}::{name}");
    node(&format!("{file}:{qualified}"), NodeKind::Class, name, &qualified, file, Language::Cfml, 1)
}

type Answer = Option<Option<(String, ResolvedBy, f64)>>;

fn answer(ctx: &MemoryContext, language: Language, kind: ReferenceKind, name: &str, from: &str) -> Answer {
    let r = uref("caller", name, kind, from, language, 3);
    match_cfml_component(&r, ctx).map(|found| found.map(|f| (f.target_node_id, f.resolved_by, f.confidence)))
}

fn decided(id: &str, by: ResolvedBy, confidence: f64) -> Answer {
    Some(Some((id.to_string(), by, confidence)))
}

#[test]
fn zut_match_cfml_component_dispatch() {
    let ctx = context_of(vec![class("framework/one.cfc", "one")]);
    let one = "framework/one.cfc:framework/one.cfc::one";
    let cases: [(&str, Language, EdgeKind, &str, Answer); 9] = [
        ("not CFML", Language::Java, EdgeKind::Extends, "framework.one", None),
        ("bare supertype falls through", Language::Cfml, EdgeKind::Extends, "one", None),
        ("dotted extends", Language::Cfml, EdgeKind::Extends, "framework.one", decided(one, ResolvedBy::QualifiedName, 0.9)),
        ("relative implements", Language::Cfscript, EdgeKind::Implements, "framework/one", decided(one, ResolvedBy::FilePath, 0.95)),
        ("unmatched path does not fall through", Language::Cfml, EdgeKind::Extends, "missing.Thing", Some(None)),
        ("relative instantiates falls through", Language::Cfml, EdgeKind::Instantiates, "framework/one", None),
        ("dotted instantiates", Language::Cfml, EdgeKind::Instantiates, "framework.one", decided(one, ResolvedBy::QualifiedName, 0.9)),
        ("include is left to match_cfml_include", Language::Cfml, EdgeKind::Imports, "framework/one.cfm", None),
        ("dotted call is a member chain", Language::Cfml, EdgeKind::Calls, "framework.one", None),
    ];
    for (case, language, kind, name, expected) in cases {
        assert_eq!(answer(&ctx, language, kind.into(), name, "Main.cfc"), expected, "{case}");
    }
}
