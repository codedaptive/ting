// codechi:test rit
use super::test_support::{all_of_kind, first_of_kind, with_tree};
use super::vb_with_target;
use ::extract_base::tree_sitter::WalkSource;

/// The target text of each `.Member` access (with-member accesses, then member initializers), in pre-order.
fn targets(source: &str) -> Vec<Option<String>> {
    let mut out = Vec::new();
    with_tree(source, |root| {
        let mut nodes = all_of_kind(root, "with_member_access_expression");
        nodes.extend(all_of_kind(root, "member_initializer"));
        out = nodes.into_iter().map(|n| vb_with_target(n, &WalkSource::utf8(source)).map(|t| source[t.byte_range()].to_string())).collect();
    });
    out
}

#[test]
fn zut_a_with_block_member_is_read_through_its_expression() {
    let source = "Class C\n    Sub M(x As Holder)\n        With x\n            .Value = 1\n        End With\n    End Sub\nEnd Class\n";
    assert_eq!(targets(source), [Some("x".to_string())]);
}

#[test]
fn zut_a_nested_with_expression_is_read_through_the_outer_block() {
    let source = "Class C\n    Sub M(x As Holder)\n        With x\n            With .Inner\n                .Value = 1\n            End With\n        End With\n    End Sub\nEnd Class\n";
    assert_eq!(targets(source), [Some("x".to_string()), Some(".Inner".to_string())]);
}

#[test]
fn zut_an_initializer_member_is_read_through_its_creation() {
    let source = "Class C\n    Sub M()\n        Dim c = New Holder With {.Switch = True}\n    End Sub\nEnd Class\n";
    assert_eq!(targets(source), [Some("New Holder With {.Switch = True}".to_string())]);
}

#[test]
fn zut_an_anonymous_type_member_and_a_bare_node_have_no_target() {
    let source = "Class C\n    Sub M()\n        Dim a = New With {.X = 1}\n    End Sub\nEnd Class\n";
    assert_eq!(targets(source), [None]);
    with_tree(source, |root| assert!(vb_with_target(first_of_kind(root, "class_declaration"), &WalkSource::utf8(source)).is_none()));
}
