//! `Receiver.method` through the class named `Receiver`.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_qualified::match_class_method;

fn call(name: &str, file: &str) -> UnresolvedRef {
    uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        file,
        Language::Typescript,
        5,
    )
}

fn user() -> Vec<Node> {
    vec![
        node(
            "class",
            NodeKind::Class,
            "User",
            "user.ts::User",
            "user.ts",
            Language::Typescript,
            5,
        ),
        node(
            "save",
            NodeKind::Method,
            "save",
            "user.ts::User::save",
            "user.ts",
            Language::Typescript,
            15,
        ),
    ]
}

fn target(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<String> {
    match_class_method(r, &context_of(nodes)).map(|m| {
        assert_eq!(
            (m.resolved_by, m.confidence),
            (ResolvedBy::QualifiedName, 0.85)
        );
        m.target_node_id
    })
}

#[test]
fn a_method_of_the_named_class_resolves() {
    assert_eq!(
        target(&call("User.save", "main.ts"), user()).as_deref(),
        Some("save")
    );
    assert_eq!(
        target(&call("User::save", "main.ts"), user()).as_deref(),
        Some("save")
    );
}

#[test]
fn another_class_s_method_of_the_same_name_does_not_match() {
    let mut nodes = user();
    nodes.push(node(
        "other",
        NodeKind::Method,
        "save",
        "doc.ts::Doc::save",
        "doc.ts",
        Language::Typescript,
        3,
    ));
    assert_eq!(
        target(&call("User.save", "doc.ts"), nodes).as_deref(),
        Some("save")
    );
}

#[test]
fn a_method_in_another_language_family_is_skipped() {
    let mut nodes = user();
    nodes[1].language = Language::Python;
    assert_eq!(target(&call("User.save", "main.ts"), nodes), None);
}
