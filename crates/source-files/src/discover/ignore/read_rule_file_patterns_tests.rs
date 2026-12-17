// codechi:test zut
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::discover::read_rule_file_patterns;

#[test]
fn read_rule_file_patterns_reads_each_file_once_in_order() {
    let files = [PathBuf::from("/x/info/exclude"), PathBuf::from("/x/global")];
    let contents = HashMap::from([
        (PathBuf::from("/x/info/exclude"), vec!["only-in-exclude/".to_string()]),
        (PathBuf::from("/x/global"), vec!["scratch/".to_string()]),
    ]);
    let mut visited = Vec::new();

    let patterns = read_rule_file_patterns(files, |path| {
        visited.push(path.to_path_buf());
        contents.get(path).cloned()
    });

    assert_eq!(patterns, vec!["only-in-exclude/", "scratch/"]);
    assert_eq!(visited, vec![PathBuf::from("/x/info/exclude"), PathBuf::from("/x/global")]);
}

#[test]
fn read_rule_file_patterns_skips_missing_files() {
    let files = [PathBuf::from("a"), PathBuf::from("missing"), PathBuf::from("b")];
    let contents = HashMap::from([
        (PathBuf::from("a"), vec!["a/".to_string()]),
        (PathBuf::from("b"), vec!["b/".to_string()]),
    ]);

    let patterns = read_rule_file_patterns(files, |path| contents.get(path).cloned());

    assert_eq!(patterns, vec!["a/", "b/"]);
}

#[test]
fn read_rule_file_patterns_does_not_read_an_empty_list() {
    let patterns = read_rule_file_patterns(Vec::<PathBuf>::new(), |_path: &Path| {
        panic!("reader must not be called for an empty list")
    });

    assert_eq!(patterns, Vec::<String>::new());
}
