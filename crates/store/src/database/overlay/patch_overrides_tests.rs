// codechi:test zit
mod integration {
    use std::collections::HashSet;

    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use super::super::patch_overrides::patch_overrides;
    use super::super::written_keys::WrittenKeys;
    use crate::database::test_store::{edge, reference};
    use crate::{EdgeKey, ReferenceKey};

    #[test]
    fn patch_overrides_only_changes_written_keys_even_for_a_shared_source() {
        let f = fixture("patch-overrides");
        let mut shadow = f.layer.unpinned_shadow().unwrap();
        let edge_key = |line| EdgeKey::from(&edge("b1", "b2", EdgeKind::Calls, Some(line)));
        let ref_key = |name| ReferenceKey::from(&reference("b1", name, "b.ts"));
        shadow.edge_overrides = HashSet::from([edge_key(4), edge_key(5)]);
        shadow.reference_overrides = HashSet::from([ref_key("gone"), ref_key("untouched")]);
        let keys = WrittenKeys {
            edge_keys: HashSet::from([edge_key(3), edge_key(4)]),
            reference_keys: HashSet::from([ref_key("replace"), ref_key("gone")]),
            ..Default::default()
        };
        patch_overrides(&f.layer.overlay, &mut shadow, &keys).unwrap();
        assert_eq!(shadow.edge_overrides, HashSet::from([edge_key(3), edge_key(5)]));
        assert_eq!(shadow.reference_overrides, HashSet::from([ref_key("replace"), ref_key("untouched")]));
    }
}
