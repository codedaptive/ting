// codechi:test zut
use std::path::{Path, PathBuf};

use super::{search_base_path, search_index_file_path};

#[test]
fn search_base_path_cases() {
    for (search, generation, base) in [
        (PathBuf::from(".ccting/ccting-search.db"), 7, ".ccting/ccting-search-base-7.db"),
        (PathBuf::from("graphs/abc.search.db"), 7, "graphs/abc.search-base-7.db"),
        (
            search_index_file_path(Path::new(".ccting/ccting.db")),
            4,
            ".ccting/ccting-search-base-4.db",
        ),
        (
            search_index_file_path(Path::new(".index/ccting-own-3.db")),
            4,
            ".index/ccting-own-3.search-base-4.db",
        ),
    ] {
        assert_eq!(
            search_base_path(&search, generation),
            Path::new(base),
            "{}",
            search.display()
        );
    }
}
