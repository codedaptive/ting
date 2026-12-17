//! Exact-name matching: eligibility filters, the single-candidate confidences, ranking and the ceiling.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};
use resolve_exact::match_by_exact_name;
use resolve_go_memo::GoMemo;
use resolve_name_memo::ExactNameMemo;

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 5)
}

fn func(id: &str, name: &str, file: &str, language: Language, line: u32) -> Node {
    node(
        id,
        NodeKind::Function,
        name,
        &format!("{file}::{name}"),
        file,
        language,
        line,
    )
}

fn target(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    match_by_exact_name(r, &context_of(nodes), &[], &ExactNameMemo::default(), &GoMemo::default()).map(|m| {
        assert_eq!(m.resolved_by, ResolvedBy::ExactMatch);
        (m.target_node_id, m.confidence)
    })
}

#[test]
fn import_nodes_are_never_candidates() {
    let import = node(
        "i",
        NodeKind::Import,
        "react",
        "a.ts::react",
        "a.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(
        target(&call("react", "b.ts", Language::Typescript), vec![import]),
        None
    );
}

#[test]
fn an_inheritance_reference_needs_a_type() {
    let r = uref(
        "c",
        "Error",
        EdgeKind::Extends.into(),
        "a.rs",
        Language::Rust,
        1,
    );
    let variant = node(
        "v",
        NodeKind::EnumMember,
        "Error",
        "a.rs::E::Error",
        "a.rs",
        Language::Rust,
        3,
    );
    assert_eq!(target(&r, vec![variant.clone()]), None);
    let class = node(
        "t",
        NodeKind::Trait,
        "Error",
        "a.rs::Error",
        "a.rs",
        Language::Rust,
        1,
    );
    assert_eq!(target(&r, vec![variant, class]), Some(("t".into(), 0.9)));
}

#[test]
fn an_imports_reference_never_targets_a_member() {
    let r = uref(
        "c",
        "path",
        EdgeKind::Imports.into(),
        "a.ts",
        Language::Typescript,
        1,
    );
    let prop = node(
        "p",
        NodeKind::Property,
        "path",
        "b.ts::I::path",
        "b.ts",
        Language::Typescript,
        2,
    );
    assert_eq!(target(&r, vec![prop]), None);
}

#[test]
fn exact_name_family_a_value_reference_stays_in_its_language_family() {
    let r = uref(
        "c",
        "go",
        ReferenceKind::FunctionRef,
        "a.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(
        target(&r, vec![func("py", "go", "x.py", Language::Python, 1)]),
        None
    );
    // TypeScript and JavaScript share a family, so a lone JavaScript candidate scores 0.9.
    assert_eq!(
        target(&r, vec![func("js", "go", "x.js", Language::Javascript, 1)]),
        Some(("js".into(), 0.9))
    );
}
