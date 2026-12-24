// codechi:test zut
use std::path::Path;

use super::search_tier_path;

#[test]
fn search_tier_path_cases() {
    let plain = "ccting-search.db";
    for (search, suffix, expected) in [
        (plain, "", Some("ccting-search.db")),
        (plain, "-delta", Some("ccting-search-delta.db")),
        (plain, "-base-0", Some("ccting-search-base-0.db")),
        (plain, "-base-7", Some("ccting-search-base-7.db")),
        ("graphs/abc.search.db", "-base-12", Some("graphs/abc.search-base-12.db")),
        (plain, "-base-", None),
        (plain, "-base-07", None),
        (plain, "-base--1", None),
        (plain, "-base-+7", None),
        (plain, "-base-9223372036854775808", None),
        (plain, "-x", None),
    ] {
        assert_eq!(
            search_tier_path(Path::new(search), suffix).as_deref(),
            expected.map(Path::new),
            "{search} with suffix {suffix:?}"
        );
    }
}
