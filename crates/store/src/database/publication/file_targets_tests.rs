// codechi:test zut
use std::path::{Path, PathBuf};

use super::file_targets::file_targets;

#[test]
fn file_targets_cases() {
    for (case, files, expected) in [
        ("store only", vec!["preparing/1.db"], vec!["graphs/abc.db"]),
        (
            "store and search",
            vec!["preparing/1.db", "preparing/1.search.db"],
            vec!["graphs/abc.db", "graphs/abc.search.db"],
        ),
        (
            "every tier",
            vec![
                "preparing/1.db",
                "preparing/1.search.db",
                "preparing/1.search-delta.db",
                "preparing/1.search-base-3.db",
            ],
            vec![
                "graphs/abc.db",
                "graphs/abc.search.db",
                "graphs/abc.search-delta.db",
                "graphs/abc.search-base-3.db",
            ],
        ),
    ] {
        let files: Vec<PathBuf> = files.into_iter().map(PathBuf::from).collect();
        let expected: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        assert_eq!(file_targets(&files, Path::new("graphs/abc.db")), expected, "{case}");
    }
}
