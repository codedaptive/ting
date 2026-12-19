mod integration {
    use std::collections::HashSet;

    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use super::super::overlay_overrides::overlay_overrides;
    use crate::database::test_store::{edge, reference};
    use crate::{EdgeKey, ReferenceKey};

    #[test]
    fn reads_only_the_two_override_tables() {
        let f = fixture("overlay-overrides");
        let (edges, references) = overlay_overrides(&f.layer.overlay).unwrap();
        assert_eq!(edges, HashSet::from([EdgeKey::from(&edge("b1", "b2", EdgeKind::Calls, Some(3)))]));
        assert_eq!(references, HashSet::from([ReferenceKey::from(&reference("b1", "replace", "b.ts"))]));
    }
}
