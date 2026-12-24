// codechi:test zit
mod integration {
    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{edge, reference, writer};
    use crate::layer_file::{
        EdgeOverride, HeldPath, LayerBelow, LayerFileReads, LayerFileWrites, LayerHides,
        LayerIdentity, NodePair, OverrideCause, ReferenceOverride,
    };
    use crate::{EdgeKey, IndexLayer, LayerSearchTotals, LayeredStore, ReferenceKey, SearchTotals};

    #[test]
    fn zit_layers_below_are_replaced_and_read_nearest_first() {
        let (dir, base) = writer("layers-below");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let near = LayerBelow {
            depth: 1, identity: "parent".into(),
            commit: "abc".into(), scope_digest: "scope-a".into(),
        };
        let far = LayerBelow {
            depth: 2, identity: "root".into(),
            commit: "def".into(), scope_digest: "scope-b".into(),
        };
        layer.replace_layers_below(&[far.clone(), near.clone()]).unwrap();
        assert_eq!(layer.layers_below_nearest_first().unwrap(), [near.clone(), far]);
        layer.replace_layers_below(std::slice::from_ref(&near)).unwrap();
        assert_eq!(layer.layers_below_nearest_first().unwrap(), [near]);
    }

    #[test]
    fn zit_layer_identity_and_search_totals_are_local() {
        let (dir, base) = writer("layer-file-totals");
        let totals = LayerSearchTotals {
            own: SearchTotals { documents: 3, tokens: 13 },
            hidden: SearchTotals { documents: 1, tokens: 7 },
        };
        base.write_layer_search_totals(&totals).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(LayerFileReads::search_totals(&layer).unwrap(), None);
        for value in [totals, LayerSearchTotals::default()] {
            layer.write_search_totals(&value).unwrap();
            assert_eq!(LayerFileReads::search_totals(&layer).unwrap(), Some(value));
        }
        layer.replace_held_paths(&["gone"], &[], &["gone"]).unwrap();
        assert_eq!(layer.layer_identity().unwrap(), LayerIdentity {
            recorded: None, content_revision: layer.content_revision().unwrap(),
        });
    }

    #[test]
    fn zit_hides_includes_keys_without_causes_and_sorted_paths() {
        let f = fixture("layer-file-hides");
        let layer = &f.layer;
        let held = [
            HeldPath { path: "z.ts".into(), blob_id: None },
            HeldPath { path: "a.ts".into(), blob_id: Some("blob".into()) },
        ];
        layer.replace_held_paths(&["a.ts", "c.ts", "z.ts"], &held, &["c.ts"]).unwrap();
        assert_eq!(LayerFileReads::held_paths(layer).unwrap(), [held[1].clone(), held[0].clone()]);
        let pair = NodePair { layer_node_id: "new-a".into(), base_node_id: "old-a".into() };
        LayerFileWrites::replace_node_pairs(layer, "a.ts", std::slice::from_ref(&pair)).unwrap();
        let edge = EdgeKey::from(&edge("b1", "b2", EdgeKind::Calls, Some(3)));
        let reference = ReferenceKey::from(&reference("b1", "replace", "b.ts"));
        assert_eq!(layer.drop_override_causes(&[OverrideCause::Name("absent".into())]).unwrap(), 0);
        assert_eq!(layer.edge_overrides().unwrap(), [EdgeOverride {
            hidden: edge.clone(), causes: Default::default(),
        }]);
        assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride {
            hidden: reference.clone(), causes: Default::default(),
        }]);
        assert_eq!(layer.hides().unwrap(), LayerHides {
            held_paths: vec!["a.ts".into(), "z.ts".into()],
            tombstones: vec!["c.ts".into(), "d.ts".into()],
            pairs: vec![pair], hidden_edges: vec![edge], hidden_references: vec![reference],
        });
    }
}
