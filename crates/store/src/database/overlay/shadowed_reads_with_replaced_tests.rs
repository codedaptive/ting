// codechi:test zit
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::node;

#[test]
fn a_node_already_hidden_by_its_path_is_not_also_replaced() {
    let shadow = shadow().with_replaced(vec![node("gone", "gone", "gone.ts", 1), node("other", "o", "o.ts", 1)]);
    assert!(!shadow.replaces_node("gone"));
    assert!(shadow.hides_node("gone"));
    assert!(shadow.replaces_node("other"));
    assert_eq!(shadow.replaced.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["other"]);
}
