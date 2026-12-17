// codechi:test rit
use super::search_hits;
use crate::orphans::{SearchHits, TextHit};
use tool_support::text_search::{GrepTruncated, RawHit, RawSearchResult};

#[test]
fn maps_hits_and_unread_files_without_truncation() {
    let raw = RawSearchResult {
        pattern: "needle".into(), files_searched: 9,
        hits: vec![RawHit { path: "src/a.rs".into(), line: 42, text: "a needle".into(), cut_surrogate: Some(0xd800), column: Some(3) }],
        truncated: GrepTruncated { files: 3, hits: 0 },
    };
    assert_eq!(search_hits(raw), SearchHits { hits: vec![TextHit { path: "src/a.rs".into(), line: 42, text: "a needle".into() }], truncated: false, unread: 3 });
}

#[test]
fn one_dropped_hit_marks_search_truncated() {
    let raw = RawSearchResult { pattern: "x".into(), files_searched: 1, hits: vec![], truncated: GrepTruncated { files: 0, hits: 1 } };
    assert_eq!(search_hits(raw), SearchHits { hits: vec![], truncated: true, unread: 0 });
}
