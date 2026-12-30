// codechi:test zut
use std::path::{Path, PathBuf};

use super::search_file_owner;

#[test]
fn search_file_owner_cases() {
    for (candidate, expected) in [
        ("graphs/abc.search.db", Some(("graphs/abc.db", 0))),
        ("graphs/abc.search-delta.db", Some(("graphs/abc.db", 0))),
        ("graphs/abc.search-base-7.db", Some(("graphs/abc.db", 0))),
        ("graphs/abc.search-3.db", Some(("graphs/abc.db", 3))),
        ("graphs/abc.search-3-delta.db", Some(("graphs/abc.db", 3))),
        ("graphs/abc.search-3-base-2.db", Some(("graphs/abc.db", 3))),
        (".index/ccting-own-2.search-1.db", Some((".index/ccting-own-2.db", 1))),
        ("graphs/abc.db", None),
        ("graphs/abc.search-03.db", None),
        ("graphs/abc.search-0.db", None),
        ("graphs/abc.search.db-wal", None),
        ("graphs/abc.search-3x.db", None),
        ("graphs/abc.txt", None),
    ] {
        assert_eq!(
            search_file_owner(Path::new(candidate)),
            expected.map(|(store, generation)| (PathBuf::from(store), generation)),
            "{candidate}"
        );
    }
}
