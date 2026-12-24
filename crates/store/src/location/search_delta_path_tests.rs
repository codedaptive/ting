// codechi:test zut
use std::path::Path;

use super::search_delta_path;

#[test]
fn search_delta_path_cases() {
    for (search, delta) in [
        (".ccting/ccting-search.db", ".ccting/ccting-search-delta.db"),
        ("graphs/abc.search.db", "graphs/abc.search-delta.db"),
    ] {
        assert_eq!(search_delta_path(Path::new(search)), Path::new(delta), "{search}");
    }
}
