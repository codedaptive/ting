// codechi:test zut
use super::search_index_file_path;
use std::path::Path;

#[test]
fn search_index_file_path_cases() {
    for (store, search) in [
        (".ccting/ccting.db", ".ccting/ccting-search.db"),
        ("graphs/abc.db", "graphs/abc.search.db"),
        ("graphs/preparing/7.db", "graphs/preparing/7.search.db"),
        (".index/ccting-own-3.db", ".index/ccting-own-3.search.db"),
    ] {
        assert_eq!(search_index_file_path(Path::new(store)), Path::new(search), "{store}");
    }
}
