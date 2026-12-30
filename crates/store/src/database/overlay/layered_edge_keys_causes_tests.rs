// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use super::super::layered_edge_keys::layered_edge_keys;
    use super::super::layered_row_ids_fixture_tests::fixture;
    use crate::database::keys::{EdgeKey, HideCauses};
    use crate::database::test_store::{edge, file, node};
    use crate::layer_file::OverrideCause;
    use crate::{EdgeWrites, FileWrites, NodePair, StoreBatch};

    #[test]
    fn zit_a_base_id_hidden_by_an_override_returns_its_causes_and_no_key_to_delete() {
        let named = |text: &str| BTreeSet::from([OverrideCause::Name(text.into())]);
        let base_edge = edge("a", "b", EdgeKind::Calls, Some(1));
        let paired_edge = edge("a", "b2", EdgeKind::Calls, Some(1));
        let cases = [
            ("an overridden id gives its causes, a node-hidden id drops", false, false, EdgeKey::from(&base_edge)),
            ("a paired target gives them under the key the layer shows", true, false, EdgeKey::from(&paired_edge)),
            ("an id whose key the layer holds itself gives its causes", false, true, EdgeKey::from(&base_edge)),
        ];
        for (case, paired, own, expected) in cases {
            let (_dir, layer) = fixture("layered-edge-keys-overridden");
            if paired {
                let nodes = [node("b2", "b", "b.ts", 2)];
                let files = [file("b.ts", "b2")];
                let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
                FileWrites::replace_file_rows(&layer, &["b.ts"], &batch).unwrap();
                let pair = NodePair { layer_node_id: "b2".into(), base_node_id: "b".into() };
                assert_eq!(layer.replace_node_pairs("b.ts", &[pair]).unwrap(), 1, "{case}");
            }
            let shown = EdgeKey::from(if paired { &paired_edge } else { &base_edge });
            let first = HideCauses::from([(shown.clone(), named("first"))]);
            assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[shown], &first).unwrap(), 1, "{case}: hide");
            if own {
                let edges = [base_edge.clone()];
                FileWrites::write_batch(&layer, &StoreBatch { edges: &edges, ..Default::default() }).unwrap();
            }
            let shadow = layer.write_shadow().unwrap();
            let causes = HideCauses::from([(1, named("second")), (2, named("node-hidden"))]);
            let (keys, key_causes) = layered_edge_keys(&layer, &shadow, &[1, 2], &causes).unwrap();
            assert!(keys.is_empty(), "{case}: {keys:?}");
            assert_eq!(key_causes, HideCauses::from([(expected, named("second"))]), "{case}");
        }
    }
}
