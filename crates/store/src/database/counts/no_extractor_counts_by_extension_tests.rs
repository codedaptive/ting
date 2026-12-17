// codechi:test rit
mod integration {
    use std::collections::BTreeMap;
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
    fn zit_no_extractor_counts_by_extension() {
        let cases: &[(&[&str], &[(&str, usize)], usize)] = &[
            (&["A.RS", "b.rs", "c.PY", "Makefile", ".env", "dir.d/Makefile"], &[("py", 1), ("rs", 2)], 6),
            (&["A.RS", "b.rs", "c.PY"], &[("py", 1), ("rs", 2)], 3),
        ];
        let mut failures = Vec::new();
        for (paths, expected, count) in cases {
            let result = std::panic::catch_unwind(|| {
                let (_dir, store) = writer("no-extractor-by-extension");
                let mut files: Vec<_> = paths.iter().map(|path| {
                    let mut row = file(path, path);
                    row.node_count = 0;
                    row.errors = Some(vec![ExtractionError { message: "extraction".into(), file_path: None, line: None, column: None, severity: Severity::Warning, code: Some("no_extractor".into()) }]);
                    row
                }).collect();
                files.push(file("clean.RS", "clean"));
                store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
                let expected: BTreeMap<String, usize> = expected.iter().map(|(k, v)| (k.to_string(), *v)).collect();
                assert_eq!(store.no_extractor_counts_by_extension().unwrap(), expected);
                assert_eq!(DefaultFileReads(&store).no_extractor_counts_by_extension().unwrap(), expected);
                assert_eq!(store.no_extractor_count().unwrap(), *count);
                if *count == 3 { assert_eq!(expected.values().sum::<usize>(), *count); }
            });
            if result.is_err() { failures.push(paths); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
