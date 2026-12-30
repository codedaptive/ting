// codechi:test rit
use super::has_files_under::has_files_under;
use shared::{FileRecord, Language};

fn record(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(), content_hash: String::new(), language: Language::Typescript,
        size: 0, modified_at: 0, indexed_at: 0, node_count: 0, errors: None, test_level: None, generated: None,
        reads_env: None,
    }
}

#[test]
fn zut_indexed_descendant_covers_directory() {
    assert!(has_files_under(&[record("vendor/child/src/app.ts")], "vendor/child"));
}

#[test]
fn zut_similarly_named_sibling_does_not_cover_directory() {
    assert!(!has_files_under(&[record("vendor/childish/app.ts")], "vendor/child"));
}

#[test]
fn zut_directory_name_alone_is_not_a_descendant() {
    assert!(!has_files_under(&[record("vendor/child")], "vendor/child"));
}

#[test]
fn zut_empty_index_does_not_cover_directory() {
    assert!(!has_files_under(&[], "vendor/child"));
}
