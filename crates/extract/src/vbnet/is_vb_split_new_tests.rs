// codechi:test zit
use super::is_vb_split_new;
use super::test_support::{all_of_kind, with_tree};

/// Each object creation's text and verdict, in pre-order.
fn verdicts(source: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    with_tree(source, |root| {
        out = all_of_kind(root, "object_creation_expression")
            .into_iter()
            .map(|n| (source[n.byte_range()].to_string(), is_vb_split_new(n)))
            .collect();
    });
    out
}

#[test]
fn zut_a_qualified_type_after_new_splits_at_its_first_name() {
    let source = "Class C\n    Sub M()\n        Dim h = New Sites.Holder\n    End Sub\nEnd Class\n";
    assert_eq!(verdicts(source), [("New Sites".to_string(), true)]);
}

#[test]
fn zut_a_value_new_with_parentheses_or_an_initializer_is_not_split() {
    let source = "Class C\n    Sub M()\n        Dim n = New Holder().Normal\n        Dim c = New Holder With {.Switch = True}\n    End Sub\nEnd Class\n";
    assert_eq!(
        verdicts(source),
        [("New Holder()".to_string(), false), ("New Holder With {.Switch = True}".to_string(), false)]
    );
}

#[test]
fn zut_other_nodes_are_not_split() {
    with_tree("Class C\nEnd Class\n", |root| assert!(!is_vb_split_new(root)));
}
