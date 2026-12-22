// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::explore::record_reads::record_reads;
    use crate::SyncReads;

    #[test]
    fn zit_layered_pending_references_in_files_count() {
        let cases: &[(&[&str], usize)] = &[
            (&["b.ts"], 2),
            (&["a.ts"], 1),
            (&["a.ts", "b.ts"], 3),
            (&["d.ts"], 0),
            (&["a.ts", "a.ts", "b.ts"], 3),
            (&[], 0),
        ];
        for &(files, expected) in cases {
            let f = fixture("layered-pending-files-count");
            let files: Vec<String> = files.iter().map(|file| (*file).into()).collect();
            assert_eq!(f.layer.pending_references_in_files_count(&files).unwrap(), expected, "layer {files:?}");
            assert_eq!(f.oracle.pending_references_in_files_count(&files).unwrap(), expected, "oracle {files:?}");
            assert_eq!(f.layer.into_store().pending_references_in_files_count(&files).unwrap(), expected, "handle {files:?}");
        }
    }

    #[test]
    fn zit_layered_empty_pending_files_do_not_read_overlay_references() {
        let f = fixture("layered-pending-files-empty");
        let reads = record_reads(&f.layer.overlay);
        assert_eq!(f.layer.pending_references_in_files_count(&[]).unwrap(), 0);
        assert!(f.layer.pending_references_in_files_after(&[], 0, 10, None).unwrap().is_empty());
        assert!(reads.lock().unwrap().iter().all(|(table, _)| table != "unresolved_refs"));
    }
}
