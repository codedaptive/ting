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

fn lexical_fixture(file: &str, language: Language) -> Vec<Node> {
    let mut outer = at(
        "outer", NodeKind::Function, "outer", "outer", file, language, 10,
    );
    outer.end_line = 20;
    let mut nested = at(
        "nested", NodeKind::Function, "handler", "outer::handler", file, language, 12,
    );
    nested.end_line = 14;
    vec![outer, nested]
}

fn lexical_ref(name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        line,
    )
}

#[test]
fn lexical_reach_python_nested_outside_is_not_resolved() {
    // Fork name-matcher.ts:1601-1608 filters functions outside their lexical scope.
    assert_eq!(
        pick(
            &lexical_ref("handler", "a.py", Language::Python, 30),
            lexical_fixture("a.py", Language::Python),
        ),
        None
    );
}

#[test]
fn lexical_reach_python_nested_inside_is_resolved() {
    // Fork name-matcher.ts:1601-1608 retains functions inside their lexical scope.
    assert_eq!(
        pick(
            &lexical_ref("handler", "a.py", Language::Python, 15),
            lexical_fixture("a.py", Language::Python),
        ),
        Some(("nested".into(), 0.95))
    );
}

#[test]
fn lexical_reach_cross_file_unreachable_namesake_blocks_guess() {
    // Fork name-matcher.ts:1601-1608, :1688: unreachable names still count against a cross-file guess.
    let mut nodes = lexical_fixture("a.py", Language::Python);
    nodes.push(at(
        "top", NodeKind::Function, "handler", "handler", "b.py", Language::Python, 1,
    ));
    assert_eq!(pick(&lexical_ref("handler", "c.py", Language::Python, 30), nodes), None);
}
