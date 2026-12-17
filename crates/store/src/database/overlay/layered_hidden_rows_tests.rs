// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;

    #[test]
    fn zit_counts_what_the_shadow_hides_in_the_base_and_the_shared_overlay_edges() {
        let f = fixture("hidden-rows");
        let shadow = f.layer.shadowed_reads().unwrap();
        let hidden = f.layer.hidden_rows(&shadow).unwrap();
        let mut edge_lines: Vec<_> = hidden.edges.iter().map(|e| e.line).collect();
        edge_lines.sort();
        // b1 -> old-a (1) and old-a -> b1 (2) touch a hidden node; b1 -> b2 (3) is overridden.
        assert_eq!(edge_lines, [Some(1), Some(2), Some(3)]);
        let mut paths: Vec<_> = hidden.files.iter().map(|file| file.path.as_str()).collect();
        paths.sort();
        assert_eq!(paths, ["a.ts", "d.ts"]);
        // old-a's "hidden" (hidden node) and b1's "replace" (overridden key).
        assert_eq!(hidden.pending_references, 2);
        // The overlay's b2 -> b1 (4) is the base's visible b2 -> b1.
        assert_eq!(hidden.duplicate_edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(4)]);
    }
}
