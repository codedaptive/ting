// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use super::super::shadow_with_paths::shadow_with_paths;

    #[test]
    fn zit_adds_the_paths_and_the_base_nodes_at_the_new_ones() {
        let f = fixture("shadow-with-paths");
        let shadow = f.layer.shadowed_reads().unwrap();
        let wider = shadow_with_paths(&*f.layer.base, &shadow, &["a.ts", "b.ts", "none.ts"], &[]).unwrap();
        assert!(wider.hides_path("b.ts") && wider.hides_path("none.ts") && wider.hides_path("d.ts"));
        assert!(wider.hides_node("b1") && wider.hides_node("b2") && wider.hides_node("old-a"));
        // old-a, old-d, b1, b2: a.ts was already shadowed, so its node is not added again.
        assert_eq!(wider.nodes.len(), 4);
        assert_eq!(wider.edge_overrides, shadow.edge_overrides);
        assert_eq!(wider.reference_overrides, shadow.reference_overrides);
        assert!(!shadow.hides_path("b.ts"));
    }
}
