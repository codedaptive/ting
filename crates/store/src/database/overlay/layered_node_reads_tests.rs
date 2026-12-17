// codechi:test rit
mod integration {
    use shared::NodeKind;
    use super::super::overlay_fixture_tests::fixture;
    use crate::{NameSubstringOptions, NodeReads};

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
