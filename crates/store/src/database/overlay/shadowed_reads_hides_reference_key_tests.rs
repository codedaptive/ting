use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::reference;
use crate::ReferenceKey;

#[test]
fn hidden_source_or_overridden_key() {
    let shadow = shadow();
    for (source, name, hidden) in [("gone", "any", true), ("x", "name", true), ("x", "other", false)] {
        let key = ReferenceKey::from(&reference(source, name, "x.ts"));
        assert_eq!(shadow.hides_reference_key(&key), hidden, "{key:?}");
    }
}
