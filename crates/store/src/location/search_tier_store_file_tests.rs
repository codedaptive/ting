// codechi:test zut
use std::path::Path;

use super::search_tier_store_file;

#[test]
fn search_tier_store_file_cases() {
    for (input, expected) in [
        ("graphs/abc.search.db", Some("graphs/abc.db")),
        ("graphs/abc.search-delta.db", Some("graphs/abc.db")),
        ("graphs/abc.search-base-3.db", Some("graphs/abc.db")),
        (".ccting/ccting-search.db", Some(".ccting/ccting.db")),
        (".ccting/ccting-search-delta.db", Some(".ccting/ccting.db")),
        (".ccting/ccting-own-2.search-base-0.db", Some(".ccting/ccting-own-2.db")),
        ("graphs/abc.db", None),
        (".ccting/ccting.db", None),
        ("graphs/abc.search-base-07.db", None),
        ("graphs/abc.search.db-wal", None),
        ("graphs/abc.search-x.db", None),
    ] {
        assert_eq!(search_tier_store_file(Path::new(input)).as_deref(), expected.map(Path::new), "{input}");
    }
}
