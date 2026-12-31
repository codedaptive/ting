// codechi:test zit
mod integration {
    use std::sync::Arc;

    use super::super::overlay_fixture_tests::fixture;
    use super::super::shadow_with_paths::shadow_with_paths;

    #[test]
    fn zit_adds_the_paths_and_the_base_nodes_at_the_new_ones() {
        let f = fixture("shadow-with-paths");
        let shadow = f.layer.shadowed_reads().unwrap();
        let mut wider = Arc::clone(&shadow);
        shadow_with_paths(&*f.layer.base, &mut wider, &["a.ts", "b.ts", "none.ts"], &[]).unwrap();
        assert!(wider.hides_path("b.ts") && wider.hides_path("none.ts") && wider.hides_path("d.ts"));
        assert!(wider.hides_node("b1") && wider.hides_node("b2") && wider.hides_node("old-a"));
        assert_eq!(wider.nodes.len(), 4);
        assert_eq!(wider.edge_overrides, shadow.edge_overrides);
        assert_eq!(wider.reference_overrides, shadow.reference_overrides);
        assert!(!shadow.hides_path("b.ts"));

        let nodes = wider.nodes.as_ptr();
        shadow_with_paths(&*f.layer.base, &mut wider, &["empty.ts"], &[]).unwrap();
        assert!(wider.hides_path("empty.ts"));
        assert_eq!(wider.nodes.as_ptr(), nodes);
    }
}
