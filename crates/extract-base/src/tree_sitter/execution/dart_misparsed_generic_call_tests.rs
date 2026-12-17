// codechi:test zit
//! `dart_misparsed_generic_call` on native Dart parses (f2b04c92 languages/dart.ts:186-252).

use super::dart_misparsed_generic_call::dart_misparsed_generic_call;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

fn operators<'t>(node: Node<'t>, found: &mut Vec<Node<'t>>) {
    if node.kind() == "relational_operator" {
        found.push(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        operators(child, found);
    }
}

/// What each relational operator of `source` names as a misparsed call's type argument, in source order.
fn type_arguments(source: &str) -> Vec<Option<String>> {
    let mut names = Vec::new();
    with_syntax("dart", source, |root| {
        let mut found = Vec::new();
        operators(root, &mut found);
        names = found
            .into_iter()
            .map(|op| dart_misparsed_generic_call(op, &WalkSource::utf8(source)).map(|(_, t)| source[t.byte_range()].to_string()))
            .collect();
    });
    names
}

// Pinned (languages/dart.ts:213-252): `ref.read<Repo>(p)` read as `(ref.read < Repo) > (p)` names `Repo` from its
// `<`; the `>` starts nothing, and neither does the plain comparison after it.
#[test]
fn generic_call_read_as_comparisons_names_its_type_argument() {
    let names = type_arguments("void f(ref, p) {\n  ref.read<Repo>(p);\n  var b = a < B;\n}\n");
    assert_eq!(names, [Some("Repo".to_string()), None, None]);
}

// Pinned (languages/dart.ts:213-218): a single comparison `a < B` is no generic call.
#[test]
fn plain_comparison_names_no_type() {
    let names = type_arguments("void f(a) {\n  var b = a < B;\n}\n");
    assert!(!names.is_empty() && names.iter().all(Option::is_none), "{names:?}");
}

// Pinned (languages/dart.ts:224, 228): spaced comparisons are not laid out as a call.
#[test]
fn spaced_comparisons_are_no_generic_call() {
    let names = type_arguments("void f(ref, p) {\n  var b = ref.read < Repo > (p);\n}\n");
    assert!(!names.is_empty() && names.iter().all(Option::is_none), "{names:?}");
}

/// The text of each misparsed call's callee in `source`, in source order.
fn callees(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    with_syntax("dart", source, |root| {
        let mut found = Vec::new();
        operators(root, &mut found);
        names = found
            .into_iter()
            .filter_map(|op| dart_misparsed_generic_call(op, &WalkSource::utf8(source)))
            .map(|(callee, _)| source[callee.byte_range()].to_string())
            .collect();
    });
    names
}

// Pinned (languages/dart.ts:188-189, 245-252): the callee is the node against the `<`, the `.read` selector a parsed
// call's argument part would follow; under `await` it is the awaited expression's last node.
#[test]
fn zut_the_callee_is_the_node_the_call_follows_past_a_prefix() {
    assert_eq!(callees("void f(ref, p) {\n  ref.read<Repo>(p);\n}\n"), [".read"]);
    assert_eq!(callees("void f(repo, id) async {\n  await repo.load<User>(id);\n}\n"), [".load"]);
}
