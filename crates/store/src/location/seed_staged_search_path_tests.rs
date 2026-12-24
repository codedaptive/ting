// codechi:test zut
use std::path::Path;

use super::seed_staged_search_path;

#[test]
fn seed_staged_search_path_cases() {
    let staged = Path::new(".ccting/ccting.db.seed-1-ab.tmp");
    for (tier, expected) in [
        ("", ".ccting/ccting.db.seed-1-ab.tmp-search.db"),
        ("-delta", ".ccting/ccting.db.seed-1-ab.tmp-search-delta.db"),
        ("-base-3", ".ccting/ccting.db.seed-1-ab.tmp-search-base-3.db"),
    ] {
        assert_eq!(seed_staged_search_path(staged, tier), Path::new(expected), "{tier}");
    }
}
