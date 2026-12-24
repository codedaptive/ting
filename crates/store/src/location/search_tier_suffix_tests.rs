// codechi:test zut
use std::path::Path;

use super::search_tier_suffix;

#[test]
fn search_tier_suffix_cases() {
    let search = ".ccting/ccting-search.db";
    for (candidate, expected) in [
        (".ccting/ccting-search.db", Some("")),
        (".ccting/ccting-search-delta.db", Some("-delta")),
        (".ccting/ccting-search-base-12.db", Some("-base-12")),
        (".ccting/ccting-search-base-.db", None),
        (".ccting/ccting-search-base-1x.db", None),
        (".ccting/ccting-search-base-04.db", None),
        (".ccting/ccting-search-base--1.db", None),
        (".ccting/other/ccting-search-delta.db", None),
        (".ccting/xyz-search-delta.db", None),
        (".ccting/ccting-search.db-wal", None),
    ] {
        assert_eq!(search_tier_suffix(Path::new(search), Path::new(candidate)).as_deref(), expected, "{candidate}");
    }
}
