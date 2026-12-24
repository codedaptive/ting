// codechi:test zit
use store::location::search_index_files;

use crate::temp_dir::TempDir;

#[test]
fn zit_search_index_files() {
    let dir = TempDir::new("search-index-files");
    for name in [
        "abc.search-base-2.db",
        "abc.search-delta.db",
        "abc.search.db",
        "abc.search.db-wal",
        "abc.search-base-1.db",
        "xyz.search-delta.db",
    ] {
        std::fs::write(dir.join(name), b"x").unwrap();
    }
    let present = [
        "abc.search.db",
        "abc.search-base-1.db",
        "abc.search-base-2.db",
        "abc.search-delta.db",
    ]
    .map(|name| dir.join(name))
    .to_vec();
    for (case, search, expected) in [
        ("every tier, the search file first", dir.join("abc.search.db"), present),
        ("missing folder", dir.join("missing/abc.search.db"), Vec::new()),
    ] {
        assert_eq!(search_index_files(&search).unwrap(), expected, "{case}");
    }
}
