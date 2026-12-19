// codechi:test rit
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use super::metadata_guard::metadata_guard;
use ::shared::FileRecord;
use ::shared::Language;
use ::repo_state::git::temp_dir;

fn record_of(path: &std::path::Path) -> FileRecord {
    let metadata = std::fs::metadata(path).unwrap();
    let modified_at = metadata.modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    FileRecord {
        path: "a.rs".into(),
        content_hash: "h".into(),
        language: Language::Rust,
        size: metadata.len(),
        modified_at,
        indexed_at: 1,
        node_count: 0,
        errors: None,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

#[test]
fn rit_a_file_as_indexed_is_unchanged_and_an_edit_or_a_removal_is_not() {
    let root = temp_dir("metadata-guard");
    std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
    let record = record_of(&root.join("a.rs"));
    let guard = metadata_guard(root.to_path_buf(), Arc::new(move |rel: &str| (rel == "a.rs").then(|| record.clone())));
    assert!(guard("a.rs"), "a read leaves size and time alone");
    assert!(!guard("other.rs"), "not indexed");
    std::fs::write(root.join("a.rs"), "fn a() {}\nfn b() {}\n").unwrap();
    assert!(!guard("a.rs"), "the size moved");
    std::fs::remove_file(root.join("a.rs")).unwrap();
    assert!(!guard("a.rs"), "gone");
}
