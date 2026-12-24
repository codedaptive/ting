// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use crate::database::test_store::{edge, reference, seeded};
    use crate::layer_file::{EdgeOverride, LayerFileReads, LayerFileWrites, OverrideCause, ReferenceOverride};
    use crate::{EdgeKey, LayeredStore, ReferenceKey};

    #[test]
    fn zit_replace_and_drop_overrides_by_key() {
        let (dir, base) = seeded("layer-override-keys");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let edge = EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None));
        let reference = ReferenceKey::from(&reference("a1", "store.get", "a.ts"));
        for causes in [
            BTreeSet::from([OverrideCause::Name("one".into())]),
            BTreeSet::from([OverrideCause::UnpairedNode("a2".into())]),
            BTreeSet::new(),
            BTreeSet::from([OverrideCause::Name("two".into())]),
        ] {
            let entry = EdgeOverride { hidden: edge.clone(), causes: causes.clone() };
            let other = ReferenceOverride { hidden: reference.clone(), causes: causes.clone() };
            layer.replace_edge_overrides(std::slice::from_ref(&entry)).unwrap();
            layer.replace_reference_overrides(std::slice::from_ref(&other)).unwrap();
            if causes.is_empty() {
                assert!(layer.edge_overrides().unwrap().is_empty());
                assert!(layer.reference_overrides().unwrap().is_empty());
            } else {
                assert_eq!(layer.edge_overrides().unwrap(), [entry]);
                assert_eq!(layer.reference_overrides().unwrap(), [other]);
            }
        }
        for expected in [1, 0] {
            assert_eq!(layer.drop_edge_overrides(std::slice::from_ref(&edge)).unwrap(), expected);
            assert_eq!(layer.drop_reference_overrides(std::slice::from_ref(&reference)).unwrap(), expected);
        }
        assert!(layer.edge_overrides().unwrap().is_empty());
        assert!(layer.reference_overrides().unwrap().is_empty());
    }
}
