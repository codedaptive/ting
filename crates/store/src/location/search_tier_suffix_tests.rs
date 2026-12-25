// codechi:test zut
use std::path::Path;

use super::search_tier_suffix;

#[test]
fn search_tier_suffix_cases() {
    let graph = "graphs/abc.search.db";
    for (search, candidate, expected) in [
        (graph, "graphs/abc.search.db", Some("")),
        (graph, "graphs/abc.search-delta.db", Some("-delta")),
        (graph, "graphs/abc.search-base-12.db", Some("-base-12")),
        (graph, "graphs/abc.search-base-07.db", None),
        (graph, "graphs/abc.search-base--1.db", None),
        (graph, "graphs/abc.search-base-.db", None),
        (graph, "graphs/abc.search-base-1x.db", None),
        (graph, "graphs/preparing/abc.search-delta.db", None),
        (graph, "graphs/xyz.search-delta.db", None),
        (graph, "graphs/abc.search.db-wal", None),
        (".ccting/ccting-search.db", ".ccting/ccting-search-delta.db", Some("-delta")),
    ] {
        assert_eq!(
            search_tier_suffix(Path::new(search), Path::new(candidate)).as_deref(),
            expected,
            "{candidate} against {search}"
        );
    }
}
