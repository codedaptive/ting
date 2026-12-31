// codechi:test zut
use super::count_candidate_changes::count_candidate_changes;
use crate::temp_dir;
use ::shared::{FileRecord, Language};
use ::source_files::hash_content;

#[test]
fn classifies_discovered_and_missing_candidates() {
    let root = temp_dir("count-candidates");
    for (path, text, expected) in [
        ("new.rs", Some("fn new() {}"), (1, 0, 0)),
        ("edit.rs", Some("fn edit() {}"), (0, 1, 0)),
        ("gone.rs", None, (0, 0, 1)),
        ("hidden.rs", Some("fn old() {}"), (0, 0, 1)),
        ("same.rs", Some("fn old() {}"), (0, 0, 0)),
        ("sparse.rs", None, (0, 0, 0)),
        ("sparse-present.rs", Some("fn dirty() {}"), (0, 0, 0)),
    ] {
        if let Some(text) = text {
            std::fs::write(root.join(path), text).unwrap();
        }
        let mut records = Vec::new();
        if path != "new.rs" {
            records.push(
                FileRecord {
                    path: path.into(),
                    content_hash: hash_content("fn old() {}"),
                    language: Language::Rust,
                    size: 0,
                    modified_at: 0,
                    indexed_at: 0,
                    node_count: 0,
                    errors: None,
                    test_level: None,
                    generated: None,
                    reads_env: None,
                },
            );
        }
        let counts = count_candidate_changes(
            &root,
            [path.to_owned()],
            &records,
            &|p, tracked| {
                assert_eq!(tracked, path != "new.rs", "{path}");
                p != "hidden.rs"
            },
            &|p| p != "sparse.rs" && p != "sparse-present.rs",
        )
        .unwrap();
        assert_eq!(
            (counts.added, counts.modified, counts.removed),
            expected,
            "{path}"
        );
    }
}
