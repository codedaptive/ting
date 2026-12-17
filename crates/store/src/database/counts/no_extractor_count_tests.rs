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
    fn zit_no_extractor_count_counts_each_no_extractor_row_once() {
        let (_dir, store) = writer("no-extractor-count");
        let error = |code: &str| ExtractionError {
            message: "extraction".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some(code.into()),
        };
        let mut none = file("none.ts", "none");
        none.node_count = 0;
        none.errors = Some(vec![error("no_extractor")]);
        let mut parse = file("parse.ts", "parse");
        parse.node_count = 0;
        parse.errors = Some(vec![error("parse_error")]);
        let mut both = file("both.ts", "both");
        both.node_count = 0;
        both.errors = Some(vec![error("no_extractor"), error("parse_error")]);
        let mut empty = file("empty.ts", "empty");
        empty.node_count = 0;
        empty.errors = Some(vec![]);
        let files = [none, parse, file("lines.ts", "lines"), both, empty];
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        assert_eq!(store.no_extractor_count().unwrap(), 1);
        assert_eq!(<Store as FileReads>::no_extractor_count(&store).unwrap(), 1);
        assert_eq!(Store::failed_parse_count(&store).unwrap(), 3);
        assert_eq!(DefaultFileReads(&store).no_extractor_count().unwrap(), 1);
    }
}
