// codechi:test rit
//! A Go call on a package-level factory's result, or on a function value's.

use super::match_go_dotted_call_chain::match_go_dotted_call_chain;
use crate::driver::go::GoMemo;
use crate::name_match::ExactNameMemo;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn go_node(qualified: &str, kind: NodeKind, file: &str, ret: Option<&str>) -> ::shared::Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(qualified, kind, name, qualified, file, Language::Go, 1);
    n.return_type = ret.map(String::from);
    n
}

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (qualified, kind, ret) in [
        ("New", NodeKind::Function, Some("Router")),
        ("Plain", NodeKind::Function, Some("Bare")),
        ("Router", NodeKind::Struct, None),
        ("Bare", NodeKind::Struct, None),
        ("Engine", NodeKind::Struct, None),
        ("Router::Route", NodeKind::Method, None),
        ("Other::Route", NodeKind::Method, None),
        ("Engine::Serve", NodeKind::Method, None),
    ] {
        ctx.add_node(go_node(qualified, kind, "pkg/pkg.go", ret));
    }
    ctx
}

#[test]
fn zut_match_go_dotted_call_chain() {
    let ctx = project();
    // (row, reference, expected (target, confidence and strategy when declared typed, original reference name))
    let rows: [(&str, &str, Option<(&str, Option<(f64, ResolvedBy)>, &str)>); 5] = [
        (
            "typed return picks its type's method over a namesake",
            "New().Route",
            Some(("Router::Route", Some((0.85, ResolvedBy::InstanceMethod)), "New().Route")),
        ),
        ("typed return without the method", "Plain().Route", None),
        (
            "no return type falls back to the unique exact name",
            "engine().Serve",
            Some(("Engine::Serve", None, "engine().Serve")),
        ),
        ("not a chain", "Route", None),
        ("a field call is not a chain", "engine.Serve", None),
    ];
    let mut report = Vec::new();
    for (row, name, expected) in rows {
        let r = uref("c", name, EdgeKind::Calls.into(), "pkg/use.go", Language::Go, 3);
        let found = match_go_dotted_call_chain(
            &r,
            &ctx,
            &SwiftMemo::default(),
            &RustMemo::default(),
            &ExactNameMemo::default(),
            &GoMemo::default(),
        );
        let ok = match (&found, expected) {
            (None, None) => true,
            (Some(f), Some((target, scored, original))) => {
                f.target_node_id == target
                    && f.original.reference_name == original
                    && scored.is_none_or(|(c, by)| f.confidence == c && f.resolved_by == by)
            }
            _ => false,
        };
        let got = found.map(|f| (f.target_node_id, f.confidence, f.resolved_by, f.original.reference_name));
        report.push(format!("{} {row}: got {got:?}", if ok { "PASS" } else { "FAIL" }));
    }
    let failed = report.iter().filter(|l| l.starts_with("FAIL")).count();
    assert_eq!(failed, 0, "{}", report.join("\n"));
}
