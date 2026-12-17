// codechi:test rit
mod integration {
    use shared::{EdgeKind, ReferenceKind};

    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{file, node};
    use crate::{EdgeKey, ReferenceKey, Store, StoreBatch};

    #[test]
    fn zit_gathers_shadowed_paths_their_base_nodes_and_the_override_keys() {
        let f = fixture("shadowed-reads-build");
        let shadow = f.layer.unpinned_shadow().unwrap();
        assert_eq!(shadow.paths.iter().map(String::as_str).collect::<Vec<_>>(), ["a.ts", "d.ts"]);
        let mut ids: Vec<_> = shadow.nodes.iter().map(|n| n.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["old-a", "old-d"]);
        assert!(shadow.replaced.is_empty());
        let edge = EdgeKey { source: "b1".into(), target: "b2".into(), kind: EdgeKind::Calls, line: Some(3), col: None };
        assert_eq!(shadow.edge_overrides.iter().collect::<Vec<_>>(), [&edge]);
        let reference = ReferenceKey {
            from_node_id: "b1".into(),
            reference_name: "replace".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 1,
            col: 2,
        };
        assert_eq!(shadow.reference_overrides.iter().collect::<Vec<_>>(), [&reference]);
    }

    #[test]
    fn zit_an_overlay_node_with_a_base_id_at_an_unshadowed_path_replaces_that_row() {
        let f = fixture("shadowed-reads-replaced");
        let nodes = [node("b2", "moved", "e.ts", 1)];
        f.layer.overlay.write_batch(&StoreBatch { nodes: &nodes, files: &[file("e.ts", "e")], ..Default::default() }).unwrap();
        let shadow = f.layer.unpinned_shadow().unwrap();
        let replaced: Vec<_> = shadow.replaced.iter().map(|n| (n.id.as_str(), n.file_path.as_str())).collect();
        assert_eq!(replaced, [("b2", "b.ts")]);
        assert!(!shadow.hides_node("b2"));
    }

    #[test]
    fn zit_a_stale_overlay_still_gathers_its_set() {
        let f = fixture("unpinned-shadow-stale");
        let writer = Store::open_writer(f.layer.base.layer_id().path()).unwrap();
        writer.write_batch(&StoreBatch { files: &[file("moved.ts", "m")], ..Default::default() }).unwrap();
        assert!(f.layer.unpinned_shadow().unwrap().hides_path("a.ts"));
    }
}
