// codechi:test zut
use std::path::Path;

use super::search_delta_path;

#[test]
fn search_delta_path_cases() {
    for (search, delta) in [
        ("ccting-search.db", "ccting-search-delta.db"),
        (".ccting/ccting-search.db", ".ccting/ccting-search-delta.db"),
        (".index/ccting.db.seed-1-ab.tmp-search.db", ".index/ccting.db.seed-1-ab.tmp-search-delta.db"),
    ] {
        assert_eq!(search_delta_path(Path::new(search)), Path::new(delta), "{search}");
    }
}
