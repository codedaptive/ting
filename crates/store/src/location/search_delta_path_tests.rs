// codechi:test zut
use std::path::{Path, PathBuf};

use super::{search_delta_path, search_index_file_path};

#[test]
fn search_delta_path_cases() {
    for (search, delta) in [
        (PathBuf::from(".ccting/ccting-search.db"), ".ccting/ccting-search-delta.db"),
        (PathBuf::from("graphs/abc.search.db"), "graphs/abc.search-delta.db"),
        (
            search_index_file_path(Path::new(".ccting/ccting.db")),
            ".ccting/ccting-search-delta.db",
        ),
        (
            search_index_file_path(Path::new(".index/ccting-own-3.db")),
            ".index/ccting-own-3.search-delta.db",
        ),
    ] {
        assert_eq!(search_delta_path(&search), Path::new(delta), "{}", search.display());
    }
}
