//! Function-as-value references: functions only (methods too outside the bare-function languages), the same file
//! first, unique-or-drop across files.

use ::resolve_base_resolver::JsImportResolver;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{Language, Node, NodeKind, ReferenceKind};
use resolve_callbacks::resolve_function_ref;
use resolve_go_memo::GoMemo;

fn fref(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        7,
    )
}

fn at(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    node(id, kind, name, qualified, file, language, line)
}

fn pick(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    resolve_function_ref(r, &context_of(nodes), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.confidence))
}

#[test]
fn the_same_file_wins_with_point_ninety_five() {
    let nodes = vec![
        at(
            "far",
            NodeKind::Function,
            "handler",
            "x.c::handler",
            "x.c",
            Language::C,
            1,
        ),
        at(
            "own",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            4,
        ),
    ];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), nodes),
        Some(("own".into(), 0.95))
    );
}

#[test]
fn same_file_overloads_pick_the_first_by_position() {
    let nodes = vec![
        at(
            "late",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            40,
        ),
        at(
            "early",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            4,
        ),
    ];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), nodes),
        Some(("early".into(), 0.9))
    );
}

#[test]
fn across_files_only_an_unambiguous_name_resolves() {
    let one = vec![at(
        "f",
        NodeKind::Function,
        "handler",
        "x.c::handler",
        "x.c",
        Language::C,
        1,
    )];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), one.clone()),
        Some(("f".into(), 0.8))
    );
    let mut two = one;
    two.push(at(
        "g",
        NodeKind::Function,
        "handler",
        "y.c::handler",
        "y.c",
        Language::C,
        1,
    ));
    assert_eq!(pick(&fref("handler", "a.c", Language::C), two), None);
}
