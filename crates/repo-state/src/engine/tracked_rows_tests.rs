// codechi:test zut
use std::collections::HashMap;

use super::tracked_rows::tracked_rows;
use ::shared::{FileRecord, Language};
use ::source_files::SourceStat;

#[test]
fn preserves_row_order_and_keys_stamps_by_path() {
    let row = |path: &str, hash: &str, size, modified_at, indexed_at| FileRecord {
        path: path.into(),
        content_hash: hash.into(),
        language: Language::Rust,
        size,
        modified_at,
        indexed_at,
        node_count: 0,
        errors: None,
        test_level: None,
        generated: None,
    };
    for (files, tracked, stamps) in [
        (vec![], vec![], HashMap::new()),
        (
            vec![row("z.rs", "first", 7, 21, 31), row("a.rs", "second", 9, 23, 33)],
            vec![("z.rs".into(), "first".into()), ("a.rs".into(), "second".into())],
            HashMap::from([
                ("z.rs".into(), (SourceStat { size: 7, modified_at: 21 }, 31)),
                ("a.rs".into(), (SourceStat { size: 9, modified_at: 23 }, 33)),
            ]),
        ),
    ] {
        assert_eq!(tracked_rows(files), (tracked, stamps));
    }
}
