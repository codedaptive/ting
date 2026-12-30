// codechi:test zit
mod integration {
    use shared::Language::{Objc, Swift};
    use shared::NodeKind::{Class, Method};
    use shared::{Node, NodeKind};
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{node, writer};
    use crate::{LayeredStore, NameSubstringOptions, NodeReads, Store, StoreBatch};

    fn objc_class(id: &str, file: &str, line: u32) -> Node {
        Node { language: Objc, kind: Class, ..node(id, id, file, line) }
    }

    #[test]
    fn zit_node_lookups_match_the_hand_built_index() {
        let f = fixture("merged-node-lookups");
        for id in ["old-a", "old-d", "b1", "b2", "new-a", "missing"] {
            assert_eq!(f.layer.node_by_id(id).unwrap(), f.oracle.node_by_id(id).unwrap());
        }
        for path in ["a.ts", "b.ts", "d.ts", "missing"] {
            assert_eq!(f.layer.nodes_by_file(path).unwrap(), f.oracle.nodes_by_file(path).unwrap());
        }
        for name in ["match-a", "match-b", "match-c", "match-e", "missing"] {
            assert_eq!(f.layer.nodes_by_name(name).unwrap(), f.oracle.nodes_by_name(name).unwrap());
            assert_eq!(f.layer.nodes_by_lower_name(name).unwrap(), f.oracle.nodes_by_lower_name(name).unwrap());
        }
        for name in ["a.ts::match-a", "a.ts::match-e", "b.ts::match-c"] {
            assert_eq!(f.layer.nodes_by_qualified_name(name).unwrap(), f.oracle.nodes_by_qualified_name(name).unwrap());
        }
        assert_eq!(f.layer.nodes_by_ids(&["old-a", "old-d", "b1", "new-a"]).unwrap(), f.oracle.nodes_by_ids(&["old-a", "old-d", "b1", "new-a"]).unwrap());
        assert_eq!(f.layer.nodes_by_kind(NodeKind::Function).unwrap(), f.oracle.nodes_by_kind(NodeKind::Function).unwrap());
    }

    #[test]
    fn zit_nodes_by_language_and_kind_across_base_and_overlay() {
        let (dir, base) = writer("layered-nodes-by-language-and-kind");
        let base_nodes = [
            objc_class("base", "a.m", 1),
            Node { language: Swift, ..objc_class("swift", "c.swift", 1) },
        ];
        base.write_batch(&StoreBatch { nodes: &base_nodes, ..StoreBatch::default() }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base))
            .unwrap().into_store();
        let overlay_nodes = [
            objc_class("overlay", "B.m", 3),
            Node { kind: Method, ..objc_class("method", "B.m", 4) },
        ];
        handle.write_batch(&StoreBatch { nodes: &overlay_nodes, ..StoreBatch::default() }).unwrap();
        let ids: Vec<_> = <Store as NodeReads>::nodes_by_language_and_kind(&handle, Objc, Class)
            .unwrap().into_iter().map(|node| node.id).collect();
        assert_eq!(ids, ["overlay", "base"]);
    }

    #[test]
    fn zit_replaced_and_deleted_nodes_are_absent() {
        let f = fixture("merged-node-hidden");
        for (id, name) in [("old-a", "match-a"), ("old-d", "match-b")] {
            assert!(f.layer.node_by_id(id).unwrap().is_none());
            assert!(f.layer.nodes_by_name(name).unwrap().is_empty());
        }
    }

    #[test]
    fn zit_prefix_limit_is_filled_after_hidden_rows_are_filtered() {
        let f = fixture("merged-node-prefix");
        let rows = f.layer.nodes_by_name_prefix("match-", 2).unwrap();
        assert_eq!(rows.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["b1", "b2"]);
        assert_eq!(rows, f.oracle.nodes_by_name_prefix("match-", 2).unwrap());
    }

    #[test]
    fn zit_substring_limit_is_filled_after_hidden_rows_are_filtered() {
        let f = fixture("merged-node-substring");
        let options = NameSubstringOptions { limit: 2, ..Default::default() };
        let rows = f.layer.nodes_by_name_substring("match-", &options).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows, f.oracle.nodes_by_name_substring("match-", &options).unwrap());
    }
}
