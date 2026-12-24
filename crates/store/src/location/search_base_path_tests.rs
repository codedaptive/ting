// codechi:test zut
use std::path::Path;

use super::search_base_path;

#[test]
fn search_base_path_cases() {
    for (search, base) in [
        (".ccting/ccting-search.db", ".ccting/ccting-search-base-7.db"),
        ("graphs/abc.search.db", "graphs/abc.search-base-7.db"),
    ] {
        assert_eq!(search_base_path(Path::new(search), 7), Path::new(base), "{search}");
    }
}
