// codechi:test zut
use std::path::{Path, PathBuf};

use super::file_targets::file_targets;
use crate::StoreError;

#[test]
fn file_targets_cases() {
    for (case, files, expected) in [
        ("store only", vec!["preparing/1.db"], Ok(vec!["graphs/abc.db"])),
        (
            "store and search",
            vec!["preparing/1.db", "preparing/1.search.db"],
            Ok(vec!["graphs/abc.db", "graphs/abc.search.db"]),
        ),
        (
            "every tier",
            vec![
                "preparing/1.db",
                "preparing/1.search.db",
                "preparing/1.search-delta.db",
                "preparing/1.search-base-3.db",
            ],
            Ok(vec![
                "graphs/abc.db",
                "graphs/abc.search.db",
                "graphs/abc.search-delta.db",
                "graphs/abc.search-base-3.db",
            ]),
        ),
        (
            "another store's tier",
            vec!["preparing/1.db", "preparing/2.search-delta.db"],
            Err("preparing/2.search-delta.db"),
        ),
    ] {
        let files: Vec<PathBuf> = files.into_iter().map(PathBuf::from).collect();
        let result = file_targets(&files, Path::new("graphs/abc.db"));
        match expected {
            Ok(paths) => {
                let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
                assert_eq!(result.unwrap(), paths, "{case}");
            }
            Err(tier) => assert!(
                matches!(&result, Err(StoreError::Unreadable { path, reason })
                    if path == Path::new(tier)
                        && reason == "not a search index file of preparing/1.search.db"),
                "{case}: {result:?}"
            ),
        }
    }
}
