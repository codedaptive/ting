// codechi:test rit
//! A Swift or Pascal call on a constructed value or a factory's result.

use super::match_dotted_call_chain::match_dotted_call_chain;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::swift::type_visibility::SwiftMemo;
use crate::test_support::swift_project;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

const PARSER: &str = "final class Parser {
    static func make() -> Parser { Parser() }
    func parse(_ s: String) -> Int { 0 }
}
final class Lexer {
    func parse(_ s: String) -> Int { 1 }
}
final class Reader {
    func read() -> Int { 0 }
}
final class Tape {
    func read() -> Int { 1 }
}
";

fn project() -> MemoryContext {
    swift_project(&[("Sources/App/Parser.swift", PARSER)])
}

fn reached(ctx: &MemoryContext, name: &str, language: Language) -> Option<String> {
    let r = uref(
        "c",
        name,
        EdgeKind::Calls.into(),
        "Sources/App/Use.swift",
        language,
        3,
    );
    let found = match_dotted_call_chain(&r, ctx, &SwiftMemo::default())?;
    assert_eq!(found.confidence, 0.85);
    assert_eq!(found.resolved_by, ResolvedBy::InstanceMethod);
    Some(ctx.get_node_by_id(&found.target_node_id)?.qualified_name)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_constructed_values_method_is_the_constructed_types() {
    let ctx = project();
    assert_eq!(
        reached(&ctx, "Reader().read", Language::Swift).as_deref(),
        Some("Reader::read")
    );
    assert_eq!(reached(&ctx, "Reader().parse", Language::Swift), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_factorys_result_has_the_type_the_factory_declares() {
    let ctx = project();
    assert_eq!(
        reached(&ctx, "Parser.make().parse", Language::Swift).as_deref(),
        Some("Parser::parse")
    );
    assert_eq!(
        reached(&ctx, "App.Parser.make().parse", Language::Swift).as_deref(),
        Some("Parser::parse")
    );
    assert_eq!(reached(&ctx, "Parser.make().read", Language::Swift), None);
    assert_eq!(reached(&ctx, "Lexer.make().parse", Language::Swift), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_lowercase_inner_or_a_language_that_needs_new_has_no_type() {
    let ctx = project();
    assert_eq!(reached(&ctx, "reader().read", Language::Swift), None);
    assert_eq!(reached(&ctx, "Reader().read", Language::Java), None);
    assert_eq!(reached(&ctx, "Reader.read", Language::Swift), None);
}

fn pascal_node(qualified: &str, kind: NodeKind) -> ::shared::Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node(qualified, kind, name, qualified, "Types.pas", Language::Pascal, 1)
}

#[test]
fn a_pascal_factory_without_a_return_type_returns_its_t_or_i_class() {
    let mut ctx = MemoryContext::default();
    for class in ["TFoo", "IFoo", "Foo", "TBar", "TBare"] {
        ctx.add_node(pascal_node(class, NodeKind::Class));
    }
    for method in ["TFoo::Run", "IFoo::Run", "Foo::Run", "TBar::Run"] {
        ctx.add_node(pascal_node(method, NodeKind::Method));
    }
    let mut make = pascal_node("TBar::Make", NodeKind::Method);
    make.return_type = Some("TBare".into());
    ctx.add_node(make);
    let rows: [(&str, Option<(&str, f64)>); 5] = [
        ("TFoo.Create().Run", Some(("TFoo::Run", 0.8))),
        ("IFoo.Make().Run", Some(("IFoo::Run", 0.8))),
        ("Foo.Create().Run", None),
        ("TBar.Make().Run", None),
        ("TBare.Create().Run", None),
    ];
    for (name, expected) in rows {
        let r = uref("c", name, EdgeKind::Calls.into(), "Use.pas", Language::Pascal, 1);
        let found = match_dotted_call_chain(&r, &ctx, &SwiftMemo::default());
        let got = found.map(|f| (f.target_node_id, f.confidence, f.resolved_by));
        let want = expected.map(|(id, c)| (id.to_string(), c, ResolvedBy::InstanceMethod));
        assert_eq!(got, want, "{name}");
    }
}
