mod integration {
    use std::collections::HashSet;

    use shared::Language;

    use super::super::counts_at::CountsAt;
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::keys::ReferenceKey;
    use crate::database::test_store::reference;

    #[test]
    fn merged_counts_through_the_overlay_write_handle() {
        let store = fixture("merged-counts-at");
        let handle = store.layer.into_store();
        let paths = ["a.ts", "b.ts", "b.ts", "d.ts"];
        assert_eq!(handle.file_language_counts_at(&paths).unwrap(), [(Language::Typescript, 2)]);
        let nodes = HashSet::from(["old-a".into(), "new-a".into()]);
        let keys = HashSet::from([ReferenceKey::from(&reference("b1", "replace", "b.ts"))]);
        assert_eq!(handle.pending_count_hidden(&nodes, &keys).unwrap(), 2);
        let excluded = HashSet::from(["a.ts".into(), "b.ts".into()]);
        assert_eq!(handle.latest_indexed_at_excluding(&|_| Ok(excluded.clone())).unwrap(), None);
    }
}
