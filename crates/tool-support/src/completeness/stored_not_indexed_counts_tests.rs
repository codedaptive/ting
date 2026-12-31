// codechi:test rit
use std::collections::BTreeMap;

use ::shared::{FileRecord, Node, UnresolvedReference};
use ::store::{DominantFileResult, FileReads, StoreError, SyncReads};

use super::*;

/// The counts store answers, and the metadata the walk wrote; `metadata_error` fails every metadata read.
#[derive(Default)]
struct Reads {
    failed_parse: usize,
    no_extractor: BTreeMap<String, usize>,
    fallback_only: BTreeMap<String, usize>,
    metadata: BTreeMap<String, String>,
    metadata_error: bool,
}

impl FileReads for Reads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { Ok(Vec::new()) }
    fn file_by_path(&self, _path: &str) -> Result<Option<FileRecord>, StoreError> { Ok(None) }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { Ok(Vec::new()) }
    fn cobol_files_by_stem(&self, _member: &str) -> Result<Vec<Node>, StoreError> { Ok(Vec::new()) }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { Ok(None) }
    fn failed_parse_count(&self) -> Result<usize, StoreError> { Ok(self.failed_parse) }
    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> { Ok(self.no_extractor.clone()) }
    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> { Ok(self.fallback_only.clone()) }
}

impl SyncReads for Reads {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        if self.metadata_error {
            return Err(StoreError::ReadOnly);
        }
        Ok(self.metadata.get(key).cloned())
    }
    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> { Ok(Vec::new()) }
    fn pending_references_in_files_after(&self, _: &[String], _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, StoreError> { Ok(Vec::new()) }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, StoreError> { Ok(false) }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, StoreError> { Ok(false) }
}

fn map(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
    pairs.iter().map(|(key, count)| (key.to_string(), *count)).collect()
}

fn metadata(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn source_files_count_as_code_and_data_files_and_ignored_paths_as_data() {
    let rows = [
        ("nothing", Reads::default(), (0, 0)),
        ("failed parses are code", Reads { failed_parse: 3, ..Default::default() }, (3, 0)),
        ("no-extractor by extension", Reads { no_extractor: map(&[("rs", 2), ("txt", 1), ("toml", 4)]), ..Default::default() }, (2, 5)),
        ("fallback by extension", Reads { fallback_only: map(&[("swift", 1), ("md", 2)]), ..Default::default() }, (1, 2)),
        ("a parsed data kind is code", Reads { no_extractor: map(&[("yaml", 1), ("json", 1)]), ..Default::default() }, (1, 1)),
        ("passed over code", Reads { metadata: metadata(&[("not_indexed_passed_over", "2")]), ..Default::default() }, (2, 0)),
        ("passed over data", Reads { metadata: metadata(&[("not_indexed_passed_over_data", "4")]), ..Default::default() }, (0, 4)),
        ("ignored data", Reads { metadata: metadata(&[("not_indexed_ignored_data", "3")]), ..Default::default() }, (0, 3)),
        ("ignored paths key is not read", Reads { metadata: metadata(&[("not_indexed_ignored_paths", "3")]), ..Default::default() }, (0, 0)),
        ("non-numeric, negative and empty add 0", Reads { metadata: metadata(&[("not_indexed_passed_over", "x"), ("not_indexed_passed_over_data", "-1"), ("not_indexed_ignored_data", "")]), ..Default::default() }, (0, 0)),
        (
            "everything",
            Reads {
                failed_parse: 1,
                no_extractor: map(&[("rs", 1), ("lock", 2)]),
                fallback_only: map(&[("swift", 3), ("json", 1)]),
                metadata: metadata(&[("not_indexed_passed_over", "2"), ("not_indexed_passed_over_data", "4"), ("not_indexed_ignored_data", "5")]),
                ..Default::default()
            },
            (7, 12),
        ),
    ];
    let mut failures = Vec::new();
    for (case, reads, (code, data)) in rows {
        match stored_not_indexed_counts(&reads, &reads, None) {
            Ok(actual) if actual == (NotIndexedCounts { code, data }) => {}
            other => failures.push(format!("{case}: expected ({code}, {data}), got {other:?}")),
        }
    }
    let failing = Reads { metadata_error: true, ..Default::default() };
    if !matches!(stored_not_indexed_counts(&failing, &failing, None), Err(StoreError::ReadOnly)) {
        failures.push("metadata error: the error was not returned".to_string());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
