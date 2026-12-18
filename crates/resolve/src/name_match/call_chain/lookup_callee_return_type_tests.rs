// codechi:test rit
//! The return type a called function or method declares.

use super::lookup_callee_return_type::lookup_callee_return_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn returning(
    id: &str,
    kind: NodeKind,
    name: &str,
    qn: &str,
    language: Language,
    ret: Option<&str>,
) -> Node {
    let mut n = node(id, kind, name, qn, "a/A.x", language, 1);
    n.return_type = ret.map(String::from);
    n
}

fn swift_call() -> ::resolve_base::types::UnresolvedRef {
    uref(
        "c",
        "x",
        EdgeKind::Calls.into(),
        "a/Use.swift",
        Language::Swift,
        1,
    )
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_swift_factorys_declared_type_through_the_kernel() {
    let ctx = swift_project(&[(
        "Sources/A/P.swift",
        "final class Parser {\n    static func make() -> Parser { Parser() }\n}\nfinal class Loader {\n    static func make() -> Loader? { nil }\n}\n",
    )]);
    let r = swift_call();
    assert_eq!(
        lookup_callee_return_type("Parser::make", &r, &ctx).as_deref(),
        Some("Parser")
    );
    assert_eq!(
        lookup_callee_return_type("Loader::make", &r, &ctx).as_deref(),
        Some("Loader")
    );
    assert_eq!(lookup_callee_return_type("Tape::make", &r, &ctx), None);
}

#[test]
fn the_written_class_may_be_more_or_less_qualified_than_the_nodes() {
    let ctx = {
        let mut c = MemoryContext::default();
        c.add_node(returning(
            "1",
            NodeKind::Method,
            "instance",
            "registry::instance",
            Language::Swift,
            Some("Registry"),
        ));
        c.add_node(returning(
            "2",
            NodeKind::Method,
            "shared",
            "app::Kit::shared",
            Language::Swift,
            Some("Kit"),
        ));
        c
    };
    let r = swift_call();
    assert_eq!(
        lookup_callee_return_type("details::registry::instance", &r, &ctx).as_deref(),
        Some("Registry")
    );
    assert_eq!(
        lookup_callee_return_type("Kit::shared", &r, &ctx).as_deref(),
        Some("Kit")
    );
}

#[test]
fn a_bare_callee_is_a_function_and_only_one_with_a_return_type_of_the_language() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(returning(
        "1",
        NodeKind::Method,
        "make",
        "A::make",
        Language::Swift,
        Some("A"),
    ));
    ctx.add_node(returning(
        "2",
        NodeKind::Function,
        "make",
        "make",
        Language::Kotlin,
        Some("K"),
    ));
    ctx.add_node(returning(
        "3",
        NodeKind::Function,
        "make",
        "make",
        Language::Swift,
        None,
    ));
    ctx.add_node(returning(
        "4",
        NodeKind::Function,
        "make",
        "make",
        Language::Swift,
        Some("S"),
    ));
    let r = swift_call();
    assert_eq!(
        lookup_callee_return_type("make", &r, &ctx).as_deref(),
        Some("S")
    );
}
