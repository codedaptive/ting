// codechi:test zut
use std::path::Path;

use super::search_generation_path;

#[test]
fn search_generation_path_cases() {
    for (store, generation, expected) in [
        ("graphs/abc.db", 0, "graphs/abc.search.db"),
        ("graphs/abc.db", 1, "graphs/abc.search-1.db"),
        ("graphs/abc.db", 3, "graphs/abc.search-3.db"),
        ("graphs/abc.db", 12, "graphs/abc.search-12.db"),
        (".index/ccting-own-2.db", 0, ".index/ccting-own-2.search.db"),
        (".index/ccting-own-2.db", 1, ".index/ccting-own-2.search-1.db"),
    ] {
        assert_eq!(
            search_generation_path(Path::new(store), generation),
            Path::new(expected),
            "{store} at generation {generation}"
        );
    }
}
