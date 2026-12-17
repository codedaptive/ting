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
    fn zit_fallback_only_count_counts_each_marked_row_once() {
        let (_dir, store) = writer("fallback-only-count");
        let error = |code: &str| ExtractionError {
            message: "extraction".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some(code.into()),
        };
        let mut with_nodes = file("with-nodes.ts", "with-nodes");
        with_nodes.errors = Some(vec![error("fallback_only"), error("fallback_only")]);
        let mut no_nodes = file("no-nodes.ts", "no-nodes");
        no_nodes.node_count = 0;
        no_nodes.errors = Some(vec![error("fallback_only")]);
        let mut parse = file("parse.ts", "parse");
        parse.errors = Some(vec![error("fallback_only"), error("parse_error")]);
        let mut no_extractor = file("no-extractor.ts", "no-extractor");
        no_extractor.node_count = 0;
        no_extractor.errors = Some(vec![error("fallback_only"), error("no_extractor")]);
        let mut empty = file("empty.ts", "empty");
        empty.errors = Some(vec![]);
        let files = [with_nodes, no_nodes, parse, no_extractor, file("plain.ts", "plain"), empty];
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        assert_eq!(store.fallback_only_count().unwrap(), 2);
        assert_eq!(<Store as FileReads>::fallback_only_count(&store).unwrap(), 2);
        assert_eq!(DefaultFileReads(&store).fallback_only_count().unwrap(), 2);
        assert_eq!(store.no_extractor_count().unwrap(), 1);
        assert_eq!(store.failed_parse_count().unwrap(), 1);
    }
}
