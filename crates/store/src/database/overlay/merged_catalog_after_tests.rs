// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{file, node};
    use crate::StoreBatch;

    const OVERLAY: i64 = 1 << 40;

    #[test]
    fn zit_base_rows_at_shadowed_paths_are_left_out_and_overlay_ids_are_tagged() {
        let f = fixture("merged-catalog-shadowed");
        let shadow = f.layer.shadowed_reads().unwrap();
        let rows = f.layer.merged_catalog_after(&shadow, 0, 100).unwrap();
        // Base rows 1 (old-a, a.ts) and 2 (old-d, d.ts) are at shadowed paths; new-a is the overlay's row 1.
        let rows: Vec<_> = rows.iter().map(|r| (r.row_id, r.id.as_str(), r.file_path.as_str())).collect();
        assert_eq!(rows, [(3, "b1", "b.ts"), (4, "b2", "b.ts"), (OVERLAY | 1, "new-a", "a.ts")]);
    }

    #[test]
    fn zit_a_replaced_base_row_answers_with_the_overlay_node_at_the_base_row_id() {
        let f = fixture("merged-catalog-replaced");
        let nodes = [node("b2", "moved", "e.ts", 1)];
        f.layer.overlay.write_batch(&StoreBatch { nodes: &nodes, files: &[file("e.ts", "e")], ..Default::default() }).unwrap();
        let shadow = f.layer.shadowed_reads().unwrap();
        let rows = f.layer.merged_catalog_after(&shadow, 0, 100).unwrap();
        let rows: Vec<_> = rows.iter().map(|r| (r.row_id, r.id.as_str(), r.name.as_str(), r.file_path.as_str())).collect();
        assert_eq!(rows, [(3, "b1", "match-c", "b.ts"), (4, "b2", "moved", "e.ts"), (OVERLAY | 1, "new-a", "match-e", "a.ts")]);
    }

    #[test]
    fn zit_pages_of_one_skip_the_overlay_row_answered_in_place() {
        let f = fixture("merged-catalog-pages-of-one");
        let nodes = [node("b2", "moved", "e.ts", 1), node("extra", "extra", "e.ts", 2)];
        f.layer.overlay.write_batch(&StoreBatch { nodes: &nodes, files: &[file("e.ts", "e")], ..Default::default() }).unwrap();
        let shadow = f.layer.shadowed_reads().unwrap();
        let mut after = 0;
        let mut seen = Vec::new();
        loop {
            let page = f.layer.merged_catalog_after(&shadow, after, 1).unwrap();
            let Some(row) = page.first() else { break };
            assert_eq!(page.len(), 1);
            after = row.row_id;
            seen.push((row.row_id, row.id.clone()));
        }
        let expected = [(3, "b1"), (4, "b2"), (OVERLAY | 1, "new-a"), (OVERLAY | 3, "extra")];
        assert_eq!(seen, expected.map(|(id, name)| (id, name.to_string())));
    }
}
