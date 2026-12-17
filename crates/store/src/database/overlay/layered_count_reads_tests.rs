// codechi:test rit
mod integration {
    use shared::{EdgeKind, Language, NodeKind};
    use super::super::overlay_fixture_tests::fixture;
    use crate::{CountReads, GraphCounts};

    #[test]
    fn zit_merged_graph_counts_match_the_expected_rows() {
        let f = fixture("merged-counts");
        assert_eq!(f.layer.counts().unwrap(), GraphCounts { nodes: 3, edges: 2, files: 2, pending_references: 3 });
        assert_eq!(f.layer.counts().unwrap(), f.oracle.counts().unwrap());
    }

    #[test]
    fn zit_merged_node_kind_counts_match_the_expected_rows() {
        let f = fixture("merged-node-counts");
        assert_eq!(f.layer.node_kind_counts().unwrap(), [(NodeKind::Function, 3)]);
        assert_eq!(f.layer.node_kind_counts().unwrap(), f.oracle.node_kind_counts().unwrap());
    }

    #[test]
    fn zit_merged_edge_kind_counts_match_the_expected_rows() {
        let f = fixture("merged-edge-counts");
        let counts = f.layer.edge_kind_counts().unwrap();
        assert_eq!(counts.len(), 2);
        assert!(counts.contains(&(EdgeKind::Calls, 1)));
        assert!(counts.contains(&(EdgeKind::References, 1)));
        assert_eq!(counts, f.oracle.edge_kind_counts().unwrap());
    }

    #[test]
    fn zit_merged_file_language_counts_match_the_expected_rows() {
        let f = fixture("merged-language-counts");
        assert_eq!(f.layer.file_language_counts().unwrap(), [(Language::Typescript, 2)]);
        assert_eq!(f.layer.file_language_counts().unwrap(), f.oracle.file_language_counts().unwrap());
    }
}
