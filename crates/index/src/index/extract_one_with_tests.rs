// codechi:test rit
use std::collections::HashMap;
use std::path::Path;

use super::{extract_one_with, FileOutcome};
use ::source_files::DiskFileSource;
use ::extract_base::ExtractCancel;
use ::repo_state::git::temp_dir;

fn write(root: &Path, rel: &str, body: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

#[test]
fn rit_a_set_token_records_the_file_failed_with_kernel_cancelled() {
    let root = temp_dir("extract-one-with-cancelled");
    write(&root, "src/lib.rs", b"pub fn greet() {}\n");
    let cancel = ExtractCancel::new();
    cancel.set();
    let bundle = extract_one_with(&DiskFileSource, &root, "src/lib.rs", &HashMap::new(), 1_700_000_000_000, &[], &cancel);
    assert_eq!(bundle.outcome, FileOutcome::Failed);
    assert_ne!(bundle.outcome, FileOutcome::Deferred);
    assert_eq!(bundle.errors.len(), 1);
    assert_eq!(bundle.errors[0].code.as_deref(), Some("kernel_cancelled"));
    assert_eq!(bundle.errors[0].message, "extraction cancelled");
    assert!(bundle.nodes.is_empty());
}

#[test]
fn rit_an_unset_token_indexes_the_file() {
    let root = temp_dir("extract-one-with-unset");
    write(&root, "src/lib.rs", b"pub fn greet() {}\n");
    let bundle = extract_one_with(&DiskFileSource, &root, "src/lib.rs", &HashMap::new(), 1_700_000_000_000, &[], &ExtractCancel::new());
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert!(!bundle.nodes.is_empty());
}
