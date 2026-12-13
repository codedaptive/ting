use super::*;

pub(super) fn rit_field_filters_find_what_they_ask_for_at_every_limit_from_every_source() {
    let mut index = SearchIndex::new("rank-filters-limits", &field_filter_nodes(), true);
    for limit in [1, 2, 10] {
        // Full-text search.
        assert_eq!(
            index.names("authenticate path:product/", limit, 0),
            ["authenticateUserHandler"]
        );
        assert_eq!(
            index.names("authenticate name:userhandler", limit, 0),
            ["authenticateUserHandler"]
        );
        // Substring search, when the full-text search finds nothing.
        assert_eq!(
            index.names("needle path:product/", limit, 0),
            ["zzNeedleHandler"]
        );
        // The typo fallback, past 64 spellings as near as `getUser`.
        assert_eq!(index.names("getUsar path:product/", limit, 0), ["getUser"]);
        // Filters alone.
        assert_eq!(
            index.names("kind:function name:zzzRareHandler", limit, 0),
            ["zzzRareHandler"]
        );
    }
}

pub(super) fn rit_field_filters_page_with_an_offset_through_what_they_let_through() {
    let mut index = SearchIndex::new("rank-filters-paging", &field_filter_nodes(), true);
    let mut all = index.names("kind:function path:product/", 10, 0);
    all.sort();
    assert_eq!(
        all,
        [
            "authenticateUserHandler",
            "getUser",
            "zzNeedleHandler",
            "zzzRareHandler"
        ]
    );
    let mut pages: Vec<String> = Vec::new();
    for offset in 0..4 {
        let page = index.names("kind:function path:product/", 1, offset);
        assert_eq!(page.len(), 1, "offset {offset}");
        pages.extend(page);
    }
    pages.sort();
    assert_eq!(pages, all);
    assert!(index.names("kind:function path:product/", 1, 4).is_empty());
    assert_ne!(
        index.names("kind:function", 1, 1),
        index.names("kind:function", 1, 0)
    );
}

pub(super) fn rit_field_filters_fold_non_ascii_case_and_take_percent_and_underscore_literally() {
    let mut index = SearchIndex::new("rank-filters-literal", &field_filter_nodes(), true);
    assert_eq!(
        index.names("kind:function path:ünicode/ name:öffnen", 10, 0),
        ["Öffnen"]
    );
    assert_eq!(
        index.names("kind:function name:kelvin", 1, 0),
        ["\u{212A}elvin"]
    );
    assert_eq!(
        index.names("kind:function path:percent%/", 10, 0),
        ["percent_name"]
    );
    assert_eq!(
        index.names("kind:function path:under_score/", 10, 0),
        ["percent_name"]
    );
    assert_eq!(
        index.names("kind:function name:percent_", 10, 0),
        ["percent_name"]
    );
}

pub(super) fn rit_field_filters_or_within_a_family_and_and_across() {
    let mut index = SearchIndex::new("rank-filters-or-and", &field_filter_nodes(), true);
    let mut both = index.names(
        "kind:function path:product/ path:ünicode/ name:zzzrare name:öffnen",
        10,
        0,
    );
    both.sort();
    assert_eq!(both, ["zzzRareHandler", "Öffnen"]);
    assert!(index
        .names("kind:function path:product/ name:öffnen", 10, 0)
        .is_empty());
}

pub(super) fn rit_field_filters_nothing_passes_gives_nothing_and_no_filters_leave_the_search_alone() {
    let mut index = SearchIndex::new("rank-filters-empty", &field_filter_nodes(), true);
    for query in [
        "authenticate path:absent/",
        "authenticate name:nosuchhandler",
        "kind:function path:absent/",
        "authenticate path:ünicode/",
        "authenticate name:öffnen",
        "needle path:percent%/",
        "getUsar path:percent%/",
    ] {
        assert!(index.names(query, 100, 0).is_empty(), "{query}");
    }
    assert_eq!(
        index.names("authenticate", 3, 0),
        ["authenticate", "authenticate0", "authenticate1"]
    );
}
