// codechi:test zit
mod integration {
    use crate::database::test_store::{file, seeded};
    use crate::FileReads;

    #[test]
    fn zit_status_reads_files_by_paths() {
        let (_dir, store) = seeded("files-by-paths");
        for (paths, expected) in [
            (vec!["b.ts", "missing", "b.ts", "a.ts"], vec![file("a.ts", "ha"), file("b.ts", "hb")]),
            (vec!["b.ts"], vec![file("b.ts", "hb")]),
            (vec![], vec![]),
        ] {
            assert_eq!(FileReads::files_by_paths(&store, &paths).unwrap(), expected, "{paths:?}");
        }
    }
}
