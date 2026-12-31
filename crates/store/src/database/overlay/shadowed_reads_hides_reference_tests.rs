// codechi:test zit
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::reference;

#[test]
fn hides_references_from_path_hidden_nodes_or_with_an_overridden_key() {
    let shadow = shadow();
    assert!(shadow.hides_reference(&reference("gone", "any", "gone.ts")));
    assert!(shadow.hides_reference(&reference("x", "name", "x.ts")));
    assert!(!shadow.hides_reference(&reference("x", "other", "x.ts")));
    assert!(!shadow.hides_reference(&reference("moved", "any", "kept.ts")));
    let mut moved = reference("x", "name", "x.ts");
    moved.line = 9;
    assert!(!shadow.hides_reference(&moved));
}
