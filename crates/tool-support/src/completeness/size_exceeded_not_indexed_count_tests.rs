// codechi:test rit
use std::collections::HashMap;
use std::path::Path;

use ::shared::{FileRecord, Language, Node};
use ::store::{DominantFileResult, FileReads, StoreError};

use super::*;

/// A store whose only files over the size limit are `paths`.
struct Oversize {
    paths: Vec<String>,
}

impl FileReads for Oversize {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        Ok(Vec::new())
    }
    fn file_by_path(&self, _path: &str) -> Result<Option<FileRecord>, StoreError> {
        Ok(None)
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        Ok(Vec::new())
    }
    fn cobol_files_by_stem(&self, _member: &str) -> Result<Vec<Node>, StoreError> {
        Ok(Vec::new())
    }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        Ok(None)
    }
    fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        Ok(self.paths.clone())
    }
}

#[test]
fn counts_oversize_source_files_only() {
    let root = Path::new("/nonexistent/counts_oversize_source_files_only");
    let tmpl = HashMap::from([(".tmpl".to_string(), Language::Typescript)]);
    let rows: [(&str, Option<&HashMap<String, Language>>, &[&str], usize); 8] = [
        ("empty", None, &[], 0),
        ("a parsed extension", None, &["src/big.rs"], 1),
        ("a text file", None, &["notes/big.txt"], 0),
        ("a Linguist-only programming extension", None, &["src/big.zig"], 1),
        ("a Play routes file", None, &["conf/routes"], 1),
        ("mixed", None, &["a.rs", "b.txt", "c.zig", "d.json"], 2),
        ("a custom extension, mapped", Some(&tmpl), &["templates/page.tmpl"], 1),
        ("a custom extension, not mapped", None, &["templates/page.tmpl"], 0),
    ];
    let mut failures = Vec::new();
    for (case, overrides, paths, expected) in rows {
        let files = Oversize { paths: paths.iter().map(|p| p.to_string()).collect() };
        match size_exceeded_not_indexed_count(&files, overrides, root) {
            Ok(actual) if actual == expected => {},
            other => failures.push(format!("{case}: expected {expected}, got {other:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
