// codechi:test zit
use super::super::vbnet_test_support::with_vbnet_tree;
use super::is_vbnet_constructor_shaped_array_creation;
use ::shared::Language;
use ::tree_sitter::Node;

const SOURCE: &str = "Class D\n  Sub M()\n    Dim a = New Foo(1)\n    Dim b = New Byte(3)\n    Dim c = New Foo() {New Foo(2)}\n    Dim d = New Foo(3) {}\n  End Sub\nEnd Class\n";

/// Each array creation's start line and verdict, in pre-order.
fn verdicts(language: Language) -> Vec<(usize, usize, bool)> {
    fn walk(node: Node, language: Language, out: &mut Vec<(usize, usize, bool)>) {
        if node.kind() == "array_creation_expression" {
            let at = node.start_position();
            out.push((at.row + 1, at.column, is_vbnet_constructor_shaped_array_creation(node, language)));
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            walk(child, language, out);
        }
    }
    let mut out = Vec::new();
    with_vbnet_tree(SOURCE, |root| walk(root, language, &mut out));
    out
}

#[test]
fn zut_only_an_uninitialized_user_type_is_a_construction() {
    assert_eq!(
        verdicts(Language::Vbnet),
        [(3, 12, true), (4, 12, false), (5, 12, false), (5, 23, true), (6, 12, false)]
    );
}

#[test]
fn zut_other_languages_never_match() {
    assert!(verdicts(Language::Csharp).iter().all(|(_, _, verdict)| !verdict));
}
