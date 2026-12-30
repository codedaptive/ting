// codechi:test rit
//! `Store::pending_references_in_files_after`: file restriction, keyset pages and kind split.

mod integration {
    use ::shared::{EdgeKind, ReferenceKind};
    use crate::database::test_store::{reference, writer};
    use crate::database::StoreBatch;
    use crate::HideCauses;

    #[test]
    fn zit_returns_only_references_in_the_requested_files() {
        let (_dir, store) = writer("pending-files-restriction");
        let references = [
            reference("a", "first", "a.ts"),
            reference("b", "excluded", "b.ts"),
            reference("c", "last", "c.ts"),
        ];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).expect("write");
        let rows = store
            .pending_references_in_files_after(&["c.ts".into(), "a.ts".into()], 0, 10, None)
            .expect("read");
        assert_eq!(rows.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["first", "last"]);
    }

    #[test]
    fn zit_pages_across_chunks_in_id_order_without_duplicates() {
        let (_dir, store) = writer("pending-files-chunks");
        let references = [
            reference("a", "one", "file1199.ts"),
            reference("a", "two", "file0699.ts"),
            reference("a", "three", "file0199.ts"),
            reference("a", "four", "file1198.ts"),
            reference("a", "five", "file0698.ts"),
            reference("a", "six", "file0198.ts"),
            reference("a", "seven", "file1197.ts"),
            reference("a", "eight", "file0697.ts"),
        ];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).expect("write");
        let mut files = (0..1200).rev().map(|n| format!("file{n:04}.ts")).collect::<Vec<_>>();
        files.push("file1199.ts".into());
        let mut after = 0;
        let mut names = Vec::new();
        let mut ids = Vec::new();
        for expected_len in [3, 3, 2, 0] {
            let page = store.pending_references_in_files_after(&files, after, 3, None).expect("read");
            assert_eq!(page.len(), expected_len);
            for row in page {
                after = row.row_id.expect("row id");
                ids.push(after);
                names.push(row.reference_name);
            }
        }
        assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(names, ["one", "two", "three", "four", "five", "six", "seven", "eight"]);
    }

    #[test]
    fn zit_prerequisites_split_includes_exactly_the_three_prerequisite_kinds() {
        let (_dir, store) = writer("pending-files-kinds");
        let mut import = reference("a", "import", "a.ts");
        import.reference_kind = ReferenceKind::Edge(EdgeKind::Imports);
        let mut extends = reference("a", "extends", "a.ts");
        extends.reference_kind = ReferenceKind::Edge(EdgeKind::Extends);
        let mut implements = reference("a", "implements", "a.ts");
        implements.reference_kind = ReferenceKind::Edge(EdgeKind::Implements);
        let references = [import, extends, implements, reference("a", "call", "a.ts")];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).expect("write");
        let files = ["a.ts".into()];
        let all = store.pending_references_in_files_after(&files, 0, 10, None).expect("all");
        let prerequisites = store.pending_references_in_files_after(&files, 0, 10, Some(true)).expect("prerequisites");
        let others = store.pending_references_in_files_after(&files, 0, 10, Some(false)).expect("others");
        assert_eq!(all.len(), 4);
        assert_eq!(prerequisites.len(), 3);
        assert_eq!(others.len(), 1);
        assert_eq!(prerequisites.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["import", "extends", "implements"]);
        assert_eq!(others[0].reference_name, "call");
    }

    #[test]
    fn zit_empty_files_return_no_rows_even_when_pending_rows_exist() {
        let (_dir, store) = writer("pending-files-empty");
        let references = [reference("a", "pending", "a.ts")];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).expect("write");
        assert!(store.pending_references_in_files_after(&[], 0, 10, None).expect("read").is_empty());
    }

    #[test]
    fn zit_parked_references_are_not_returned() {
        let (_dir, store) = writer("pending-files-parked");
        let references = [reference("a", "parked", "a.ts"), reference("a", "pending", "a.ts")];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).expect("write");
        let pending = store.pending_references_after(0, 10, None).expect("read pending");
        assert_eq!(store.park_references(&pending[..1], &HideCauses::new()).expect("park"), 1);
        let rows = store.pending_references_in_files_after(&["a.ts".into()], 0, 10, None).expect("read");
        assert_eq!(rows.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["pending"]);
    }

    #[test]
    fn zit_every_returned_row_has_a_row_id() {
        let (_dir, store) = writer("pending-files-row-ids");
        let references = [reference("a", "one", "a.ts"), reference("a", "two", "a.ts")];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).expect("write");
        let rows = store.pending_references_in_files_after(&["a.ts".into()], 0, 10, None).expect("read");
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| row.row_id.is_some()));
    }

    #[test]
    fn zit_zero_limit_returns_no_rows() {
        let (_dir, store) = writer("pending-files-zero-limit");
        let references = [reference("a", "pending", "a.ts")];
        store.write_batch(&StoreBatch { references: &references, ..StoreBatch::default() }).expect("write");
        assert!(store.pending_references_in_files_after(&["a.ts".into()], 0, 0, None).expect("read").is_empty());
    }
}
