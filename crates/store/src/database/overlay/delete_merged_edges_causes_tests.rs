// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use super::super::delete_merged_edges::delete_merged_edges;
    use crate::database::test_store::{edge, file, node, writer};
    use crate::layer_file::{EdgeOverride, LayerFileReads, OverrideCause};
    use crate::{EdgeKey, EdgeWrites, FileWrites, HideCauses, LayeredStore, NodePair, StoreBatch, StoreError};

    fn named(text: &str) -> BTreeSet<OverrideCause> {
        BTreeSet::from([OverrideCause::Name(text.into())])
    }

    #[test]
    fn zit_each_visible_base_key_is_hidden_with_its_own_causes_and_one_without_causes_is_refused() {
        let low = edge("a", "b", EdgeKind::Calls, Some(1));
        let high = edge("a", "b", EdgeKind::Calls, Some(2));
        let own = edge("a", "c", EdgeKind::Calls, Some(3));
        let (low_key, high_key, own_key) = (EdgeKey::from(&low), EdgeKey::from(&high), EdgeKey::from(&own));
        let both = BTreeSet::from([
            OverrideCause::Name("chosen".into()),
            OverrideCause::ModuleConfigurationFile("Cargo.toml".into()),
        ]);
        let hide = |key: &EdgeKey, causes: BTreeSet<OverrideCause>| EdgeOverride { hidden: key.clone(), causes };
        let cases: [(&str, Vec<EdgeKey>, HideCauses<EdgeKey>, Option<usize>, Vec<EdgeOverride>); 5] = [
            (
                "a base key is hidden with exactly its causes",
                vec![low_key.clone()],
                HideCauses::from([(low_key.clone(), both.clone())]),
                Some(1),
                vec![hide(&low_key, both.clone())],
            ),
            (
                "two keys in one call keep their own causes",
                vec![low_key.clone(), high_key.clone()],
                HideCauses::from([(low_key.clone(), named("first")), (high_key.clone(), named("second"))]),
                Some(2),
                vec![hide(&low_key, named("first")), hide(&high_key, named("second"))],
            ),
            ("an own edge needs no entry", vec![own_key.clone()], HideCauses::new(), Some(1), Vec::new()),
            (
                "a base key with no entry is refused after an own edge",
                vec![own_key.clone(), low_key.clone()],
                HideCauses::from([(high_key.clone(), named("other"))]),
                None,
                Vec::new(),
            ),
            (
                "a base key with an empty entry is refused",
                vec![low_key.clone()],
                HideCauses::from([(low_key.clone(), BTreeSet::new())]),
                None,
                Vec::new(),
            ),
        ];
        for (case, keys, causes, removed, hidden) in cases {
            let (dir, base) = writer("delete-merged-causes");
            base.write_batch(&StoreBatch { edges: &[low.clone(), high.clone()], ..Default::default() }).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            layer.overlay.write_batch(&StoreBatch { edges: &[own.clone()], ..Default::default() }).unwrap();
            let shadow = layer.write_shadow().unwrap();
            let result =
                layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, &causes));
            match removed {
                Some(count) => assert_eq!(result.unwrap(), count, "{case}"),
                None => {
                    assert!(matches!(result, Err(StoreError::HideWithoutCause { .. })), "{case}");
                    assert_eq!(layer.overlay.edges_out("a", &[]).unwrap(), [own.clone()], "{case}: own edge kept");
                }
            }
            let mut recorded = LayerFileReads::edge_overrides(&layer).unwrap();
            recorded.sort_by_key(|entry| entry.hidden.line);
            assert_eq!(recorded, hidden, "{case}");
        }
    }

    #[test]
    fn zit_a_second_call_over_a_hidden_key_adds_its_causes_and_none_adds_nothing() {
        let below = edge("b", "old", EdgeKind::Calls, Some(1));
        let plain = edge("b", "c", EdgeKind::Calls, Some(2));
        let shown_key = EdgeKey::from(&edge("b", "new", EdgeKind::Calls, Some(1)));
        let (below_key, plain_key) = (EdgeKey::from(&below), EdgeKey::from(&plain));
        let union = BTreeSet::from([OverrideCause::Name("first".into()), OverrideCause::Name("second".into())]);
        let cases = [
            (
                "other causes join the first",
                &plain_key,
                HideCauses::from([(plain_key.clone(), named("second"))]),
                &plain_key,
                union.clone(),
            ),
            ("an empty map leaves the first", &plain_key, HideCauses::new(), &plain_key, named("first")),
            (
                "an empty entry leaves the first",
                &plain_key,
                HideCauses::from([(plain_key.clone(), BTreeSet::new())]),
                &plain_key,
                named("first"),
            ),
            (
                "a paired target joins the base key",
                &shown_key,
                HideCauses::from([(shown_key.clone(), named("second"))]),
                &below_key,
                union,
            ),
        ];
        for (case, key, second, hidden, expected) in cases {
            let (dir, base) = writer("delete-merged-second-causes");
            base.write_batch(&StoreBatch {
                nodes: &[node("old", "target", "a.ts", 1), node("b", "b", "b.ts", 1), node("c", "c", "b.ts", 2)],
                edges: &[below.clone(), plain.clone()],
                files: &[file("a.ts", "old"), file("b.ts", "b")],
                ..Default::default()
            })
            .unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let batch = StoreBatch {
                nodes: &[node("new", "target", "a.ts", 2)],
                files: &[file("a.ts", "new")],
                ..Default::default()
            };
            FileWrites::replace_file_rows(&layer, &["a.ts"], &batch).unwrap();
            let pair = NodePair { layer_node_id: "new".into(), base_node_id: "old".into() };
            assert_eq!(layer.replace_node_pairs("a.ts", &[pair]).unwrap(), 1, "{case}");
            let keys = [key.clone()];
            let first = HideCauses::from([(key.clone(), named("first"))]);
            assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &keys, &first).unwrap(), 1, "{case}: first call");
            assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &keys, &second).unwrap(), 0, "{case}: second call");
            let recorded = LayerFileReads::edge_overrides(&layer).unwrap();
            assert_eq!(recorded, [EdgeOverride { hidden: hidden.clone(), causes: expected }], "{case}");
        }
    }

    #[test]
    fn zit_causes_outside_the_keys_join_a_hidden_key_and_delete_nothing() {
        let hidden = edge("b", "c", EdgeKind::Calls, Some(1));
        let visible = edge("b", "c", EdgeKind::Calls, Some(2));
        let (hidden_key, visible_key) = (EdgeKey::from(&hidden), EdgeKey::from(&visible));
        let (dir, base) = writer("delete-merged-causes-outside-keys");
        base.write_batch(&StoreBatch {
            nodes: &[node("b", "b", "b.ts", 1), node("c", "c", "b.ts", 2)],
            edges: &[hidden.clone(), visible],
            files: &[file("b.ts", "b")],
            ..Default::default()
        })
        .unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let first = HideCauses::from([(hidden_key.clone(), named("first"))]);
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[hidden_key.clone()], &first).unwrap(), 1);
        FileWrites::write_batch(&layer, &StoreBatch { edges: &[hidden.clone()], ..Default::default() }).unwrap();
        let second = HideCauses::from([(hidden_key.clone(), named("second")), (visible_key, named("ignored"))]);
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[], &second).unwrap(), 0);
        let causes = BTreeSet::from([OverrideCause::Name("first".into()), OverrideCause::Name("second".into())]);
        assert_eq!(LayerFileReads::edge_overrides(&layer).unwrap(), [EdgeOverride { hidden: hidden_key, causes }]);
        assert_eq!(layer.overlay.edges_out("b", &[]).unwrap(), [hidden]);
    }
}
