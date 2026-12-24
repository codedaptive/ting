// codechi:test zut
use std::path::Path;

use super::search_base_path;

#[test]
fn search_base_path_cases() {
    for (search, generation, base) in [
        ("ccting-search.db", 0, "ccting-search-base-0.db"),
        (".ccting/ccting-search.db", 7, ".ccting/ccting-search-base-7.db"),
        (".index/ccting.db.seed-1-ab.tmp-search.db", 3, ".index/ccting.db.seed-1-ab.tmp-search-base-3.db"),
    ] {
        assert_eq!(search_base_path(Path::new(search), generation), Path::new(base), "{search}");
    }
}
