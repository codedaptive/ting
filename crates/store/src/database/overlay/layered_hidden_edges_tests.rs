// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;

    #[test]
    fn zit_hidden_edges() {
        let f = fixture("hidden-edges");
        let shadow = f.layer.shadowed_reads().unwrap();
        let (edges, duplicates) = f.layer.hidden_edges_and_duplicates(&shadow).unwrap();
        let mut edge_lines: Vec<_> = edges.iter().map(|e| e.line).collect();
        edge_lines.sort();
        assert_eq!(edge_lines, [Some(1), Some(2), Some(3)]);
        assert_eq!(duplicates.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(4)]);
    }
}
