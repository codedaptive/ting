// codechi:test rit
mod integration {
    use crate::database::query::text_in_chunks::IN_CHUNK;
    use crate::database::test_store::seeded;

    #[test]
    fn reads_full_rows_past_the_first_chunk() {
        let (_dir, store) = seeded("own-reference-ids");
        let mut ids = vec![99; IN_CHUNK];
        ids.push(1);
        let rows = store.own_references_by_row_ids(&ids).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].row_id, Some(1));
        assert_eq!(rows[0].reference_name, "store.get");
        assert_eq!(rows[0].file_path.as_deref(), Some("a.ts"));
    }
}
