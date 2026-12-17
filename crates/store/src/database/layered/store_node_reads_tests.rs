// codechi:test rit
mod integration {
    use ::shared::{Node, NodeKind};
    use crate::database::test_store::seeded;
    use crate::{NameSubstringOptions, NodeReads, Store};

    fn ids(nodes: Vec<Node>) -> Vec<String> {
        let mut ids: Vec<_> = nodes.into_iter().map(|node| node.id).collect();
        ids.sort();
        ids
    }

    #[test]
    fn zit_node_by_id_finds_the_requested_node_or_none() {
        let (_dir, store) = seeded("layer-node-id");
        assert_eq!(<Store as NodeReads>::node_by_id(&store, "a1").unwrap().unwrap().name, "alpha");
        assert!(<Store as NodeReads>::node_by_id(&store, "missing").unwrap().is_none());
    }

    #[test]
    fn zit_nodes_by_ids_returns_present_ids_once() {
        let (_dir, store) = seeded("layer-node-ids");
        assert_eq!(ids(<Store as NodeReads>::nodes_by_ids(&store, &["a1", "b1", "a1", "missing"]).unwrap()), ["a1", "b1"]);
        assert!(<Store as NodeReads>::nodes_by_ids(&store, &[]).unwrap().is_empty());
    }

    #[test]
    fn zit_nodes_by_file_selects_one_file() {
        let (_dir, store) = seeded("layer-node-file");
        assert_eq!(ids(<Store as NodeReads>::nodes_by_file(&store, "a.ts").unwrap()), ["a1", "a2"]);
        assert!(<Store as NodeReads>::nodes_by_file(&store, "missing").unwrap().is_empty());
    }

    #[test]
    fn zit_nodes_by_name_selects_exact_names() {
        let (_dir, store) = seeded("layer-node-name");
        assert_eq!(ids(<Store as NodeReads>::nodes_by_name(&store, "alpha").unwrap()), ["a1", "b1"]);
        assert!(<Store as NodeReads>::nodes_by_name(&store, "missing").unwrap().is_empty());
    }

    #[test]
    fn zit_nodes_by_qualified_name_selects_exact_qualified_name() {
        let (_dir, store) = seeded("layer-node-qualified");
        assert_eq!(ids(<Store as NodeReads>::nodes_by_qualified_name(&store, "a.ts::alpha").unwrap()), ["a1"]);
        assert!(<Store as NodeReads>::nodes_by_qualified_name(&store, "missing").unwrap().is_empty());
    }

    #[test]
    fn zit_nodes_by_lower_name_finds_folded_names() {
        let (_dir, store) = seeded("layer-node-lower");
        assert_eq!(ids(<Store as NodeReads>::nodes_by_lower_name(&store, "beta").unwrap()), ["a2"]);
        assert!(<Store as NodeReads>::nodes_by_lower_name(&store, "missing").unwrap().is_empty());
    }

    #[test]
    fn zit_nodes_by_kind_selects_the_kind() {
        let (_dir, store) = seeded("layer-node-kind");
        assert_eq!(ids(<Store as NodeReads>::nodes_by_kind(&store, NodeKind::Function).unwrap()), ["a1", "a2", "b1"]);
        assert!(<Store as NodeReads>::nodes_by_kind(&store, NodeKind::Class).unwrap().is_empty());
    }

    #[test]
    fn zit_nodes_by_name_prefix_respects_the_limit() {
        let (_dir, store) = seeded("layer-node-prefix");
        assert_eq!(ids(<Store as NodeReads>::nodes_by_name_prefix(&store, "B", 1).unwrap()), ["a2"]);
        assert!(<Store as NodeReads>::nodes_by_name_prefix(&store, "missing", 10).unwrap().is_empty());
    }

    #[test]
    fn zit_nodes_by_name_substring_returns_hits_and_scores() {
        let (_dir, store) = seeded("layer-node-substring");
        let options = NameSubstringOptions::default();
        let hits = <Store as NodeReads>::nodes_by_name_substring(&store, "et", &options).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].node.id, "a2");
        assert_eq!(hits[0].score, 1.0);
        assert!(<Store as NodeReads>::nodes_by_name_substring(&store, "missing", &options).unwrap().is_empty());
    }
}
