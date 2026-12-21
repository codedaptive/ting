// codechi:test zut
use super::count_whole_tree::count_whole_tree;
use crate::temp_dir;
use ::shared::{FileRecord, Language};
use ::source_files::{hash_content, stat_of, ScanConfig};

#[test]
fn counts_each_change_once_across_worker_limits() {
    let root = temp_dir("count-whole-tree");
    let empty = temp_dir("count-empty-tree");
    let text = "fn current() {}\n";
    let mut files = Vec::new();
    for i in 0..137 {
        for kind in ["stat_a", "stat_b", "hash_a", "hash_b", "modified"] {
            let path = format!("{i:03}_{kind}.rs");
            std::fs::write(root.join(&path), text).unwrap();
            let mut row = record(path);
            if kind.starts_with("stat") {
                let metadata = std::fs::metadata(root.join(&row.path)).unwrap();
                let stat = stat_of(&metadata, metadata.len());
                row.size = stat.size;
                row.modified_at = stat.modified_at;
                row.indexed_at = stat.modified_at + 1000;
            } else if kind.starts_with("hash") {
                row.content_hash = hash_content(text);
            }
            files.push(row);
        }
    }
    for i in 0..59 {
        std::fs::write(root.join(format!("{i:03}_added.rs")), text).unwrap();
    }
    for i in 0..23 {
        files.push(record(format!("{i:03}_removed.rs")));
    }
    files.push(record("sparse.rs".into()));
    let left_out = ["sparse.rs".to_owned()].into();
    for (tree, rows, workers, expected) in [
        (&root, files.clone(), 0, (59, 137, 23)),
        (&root, files.clone(), 1, (59, 137, 23)),
        (&root, files.clone(), 4, (59, 137, 23)),
        (&root, files, 64, (59, 137, 23)),
        (&empty, Vec::new(), 4, (0, 0, 0)),
    ] {
        let counts = count_whole_tree(tree, rows, &ScanConfig::default(), &left_out, workers);
        assert_eq!((counts.added, counts.modified, counts.removed), expected, "workers={workers}");
    }
}

fn record(path: String) -> FileRecord {
    FileRecord {
        path,
        content_hash: hash_content("fn before() {}\n"),
        language: Language::Rust,
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        test_level: None,
        generated: None,
    }
}
