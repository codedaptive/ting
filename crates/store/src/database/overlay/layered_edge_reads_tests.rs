// codechi:test rit
mod integration {
    use shared::{Edge, EdgeKind};
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::edge;
    use crate::EdgeReads;

    fn sorted(mut edges: Vec<Edge>) -> Vec<Edge> {
        edges.sort_by_key(|edge| format!("{edge:?}"));
        edges
    }

    #[test]
    fn zit_endpoint_reads_match_the_oracle() {
        let f = fixture("merged-edge-endpoints");
        for id in ["old-a", "b1", "b2", "new-a", "missing"] {
            for kinds in [&[][..], &[EdgeKind::Calls][..], &[EdgeKind::References][..]] {
                assert_eq!(f.layer.edges_out(id, kinds).unwrap(), f.oracle.edges_out(id, kinds).unwrap());
                assert_eq!(f.layer.edges_in(id, kinds).unwrap(), f.oracle.edges_in(id, kinds).unwrap());
            }
        }
    }

    #[test]
    fn zit_multi_endpoint_reads_match_as_multisets() {
        let f = fixture("merged-edge-multiple");
        let ids = ["old-a", "b1", "b2", "new-a"];
        assert_eq!(sorted(f.layer.edges_out_of(&ids, &[]).unwrap()), sorted(f.oracle.edges_out_of(&ids, &[]).unwrap()));
        assert_eq!(sorted(f.layer.edges_into(&ids, &[]).unwrap()), sorted(f.oracle.edges_into(&ids, &[]).unwrap()));
    }

    #[test]
    fn zit_hidden_source_and_override_are_absent_but_incoming_edge_stays() {
        let f = fixture("merged-edge-hidden");
        let incoming = [edge("b1", "old-a", EdgeKind::Calls, Some(1))];
        assert_eq!(f.layer.edges_in("old-a", &[]).unwrap(), incoming);
        assert!(f.layer.edges_out("old-a", &[]).unwrap().is_empty());
        assert_eq!(f.layer.edges_out("b1", &[]).unwrap(), incoming);
        assert!(f.layer.edges_in("b2", &[]).unwrap().is_empty());
    }

    #[test]
    fn zit_edges_of_kind_includes_all_kinds_and_deduplicates_in_layer_order() {
        let f = fixture("merged-edge-kinds");
        let edges = f.layer.edges_of_kind(&[]).unwrap();
        assert_eq!(edges, f.oracle.edges_of_kind(&[]).unwrap());
        assert_eq!(edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect::<Vec<_>>(), [("b1", "old-a"), ("b2", "b1"), ("new-a", "b1")]);
        assert_eq!(f.layer.edges_of_kind(&[EdgeKind::Calls]).unwrap(), f.oracle.edges_of_kind(&[EdgeKind::Calls]).unwrap());
    }
}
