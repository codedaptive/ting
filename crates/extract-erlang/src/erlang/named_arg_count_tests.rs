// codechi:test zit
use super::{named_arg_count, test_support::with_root};

#[test]
fn leading_and_separating_comments_are_not_clause_parameters() {
    with_root("f(% lead\n X, % between\n Y) -> ok.", |root| {
        let clause = root.named_child(0).unwrap().named_child(0).unwrap();
        assert_eq!(named_arg_count(clause.child_by_field_name("args")), 2);
        assert_eq!(named_arg_count(None), 0);
    });
}
