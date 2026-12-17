// codechi:test rit
mod integration {
    use ::shared::{ExtractionError, FileRecord, Node, Severity};
    use crate::database::test_store::{file, writer};
    use crate::{DominantFileResult, FileReads, Store, StoreBatch, StoreError};

    struct DefaultFileReads<'a>(&'a Store);
    impl FileReads for DefaultFileReads<'_> {
        fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { self.0.all_files() }
        fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> { self.0.file_by_path(path) }
        fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { self.0.file_hashes() }
        fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError> { self.0.cobol_files_by_stem(member) }
        fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { self.0.dominant_file() }
    }

    #[test]
    fn zit_store_size_exceeded_paths() {
        let cases: &[(&str, &[(&str, &[&str])], &[&str])] = &[
            ("mixed", &[("b.rs", &["size_exceeded"]), ("A.RS", &["size_exceeded"]),
                ("conf/routes", &["size_exceeded"]), ("clean.rs", &[]),
                ("parse.rs", &["size_exceeded", "parse_error"]), ("no.rs", &["no_extractor"])],
                &["A.RS", "b.rs", "conf/routes"]),
            ("empty", &[], &[]),
        ];
        let mut failures = Vec::new();
        for (name, rows, expected) in cases {
            let result = std::panic::catch_unwind(|| {
                let (_dir, store) = writer("size-exceeded-paths");
                let files: Vec<_> = rows.iter().map(|(path, codes)| {
                    let mut row = file(path, path);
                    if !codes.is_empty() {
                        row.node_count = 0;
                        row.errors = Some(codes.iter().map(|code| ExtractionError {
                            message: "extraction".into(), file_path: None, line: None, column: None,
                            severity: Severity::Warning, code: Some((*code).into()),
                        }).collect());
                    }
                    row
                }).collect();
                store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
                assert_eq!(store.size_exceeded_paths().unwrap(), *expected, "Store {name}");
                assert_eq!(DefaultFileReads(&store).size_exceeded_paths().unwrap(), *expected, "default {name}");
            });
            if result.is_err() { failures.push(*name); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
