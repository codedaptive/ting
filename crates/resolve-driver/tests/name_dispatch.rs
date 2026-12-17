//! Port of resolution.test.ts "Name Matcher" and "Ubiquitous-name ceiling" cases, over `MemoryContext`.

use ::resolve_base_resolver::JsImportResolver;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_go_memo::GoMemo;
use resolve_driver::match_reference;
use resolve_name_memo::ExactNameMemo;
use resolve_scope_data::RustMemo;
use resolve_type_memo::SwiftMemo;

fn call(name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, line)
}

fn answer(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, ResolvedBy, f64)> {
    match_reference(r, &context_of(nodes), &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

#[test]
fn does_not_bind_a_foreign_language_name_collision() {
    let nodes = vec![
        node(
            "py:class",
            NodeKind::Class,
            "ForeignThing",
            "foreign.py::ForeignThing",
            "foreign.py",
            Language::Python,
            1,
        ),
        node(
            "py:fn",
            NodeKind::Function,
            "mystery",
            "foreign.py::mystery",
            "foreign.py",
            Language::Python,
            3,
        ),
    ];
    let new = uref(
        "build",
        "ForeignThing",
        EdgeKind::Instantiates.into(),
        "caller.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(answer(&new, nodes.clone()), None);
    assert_eq!(
        answer(&call("mystery", "Caller.swift", Language::Swift, 1), nodes),
        None
    );
}

#[test]
fn a_type_never_inherits_from_itself() {
    let class = node(
        "c",
        NodeKind::Class,
        "Same",
        "a.ts::Same",
        "a.ts",
        Language::Typescript,
        1,
    );
    let r = uref(
        "c",
        "Same",
        EdgeKind::Extends.into(),
        "a.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(answer(&r, vec![class]), None);
}

#[test]
fn swift_chained_and_member_calls_go_through_the_receiver_strategies() {
    use ::resolve_base_model::context::ResolutionContext;
    let file = "Sources/A/T.swift";
    let mut ctx = context_of(Vec::new());
    for (class, line) in [("Reader", 1), ("Tape", 4)] {
        let mut owner = node(class, NodeKind::Class, class, class, file, Language::Swift, line);
        owner.end_line = line + 2;
        ctx.add_node(owner);
        let name = format!("{class}::read");
        ctx.add_node(node(&name, NodeKind::Method, "read", &name, file, Language::Swift, line + 1));
    }
    let reached = |name: &str| {
        let r = call(name, "Sources/A/Use.swift", Language::Swift, 1);
        match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new()).map(|m| {
            (
                ctx.get_node_by_id(&m.target_node_id)
                    .unwrap()
                    .qualified_name,
                m.resolved_by,
                m.confidence,
            )
        })
    };
    assert_eq!(
        reached("Tape().read"),
        Some(("Tape::read".into(), ResolvedBy::InstanceMethod, 0.85))
    );
    assert_eq!(
        reached("tape.read"),
        Some(("Tape::read".into(), ResolvedBy::InstanceMethod, 0.8))
    );
    assert_eq!(
        reached("Reader.read"),
        Some(("Reader::read".into(), ResolvedBy::QualifiedName, 0.85))
    );
}

#[test]
fn language_registrations_do_not_overlap() {
    let ctx = resolve_context_memory::MemoryContext::default();
    resolve_driver::ReferenceResolver::new(&ctx).with_languages(|rules| {
        let mut seen = std::collections::HashSet::new();
        for rule in rules {
            assert!(!rule.languages().is_empty());
            for &language in rule.languages() {
                assert!(seen.insert(language), "two resolvers claim {language:?}");
            }
        }
        for language in [Language::Swift, Language::Cpp, Language::Erlang, Language::Cfquery, Language::Cobol] {
            assert!(seen.contains(&language), "missing {language:?}");
        }
    });
}
