// codechi:test zut
//! `extract_segment_search_words`: the fork's `__tests__/identifier-segments.test.ts` (extractSegmentSearchWords).

use crate::search::segments::extract_segment_search_words;

#[test]
fn keeps_prose_words_and_adds_camel_token_segments() {
    let words = extract_segment_search_words("auto-scroll to bottom — atBottom tracking");
    for w in ["scroll", "bottom", "tracking"] {
        assert!(words.contains(&w.to_string()), "{w}");
    }
    assert!(extract_segment_search_words("where is atBottom set").contains(&"bottom".to_string()));
}

#[test]
fn splits_multi_hump_tokens_into_every_usable_segment() {
    let words = extract_segment_search_words("trace pinFeedIfNearBottom please");
    for w in ["feed", "near", "bottom"] {
        assert!(words.contains(&w.to_string()), "{w}");
    }
}

#[test]
fn does_not_invent_segments_for_plain_prose() {
    let words = extract_segment_search_words("how does checkout work");
    assert!(words.contains(&"checkout".to_string()));
    assert!(!words.contains(&"check".to_string()));
}

#[test]
fn returns_nothing_for_an_empty_query() {
    assert!(extract_segment_search_words("").is_empty());
}

#[test]
fn orders_prose_words_before_segments() {
    assert_eq!(
        extract_segment_search_words("trace atBottomEdge"),
        vec!["trace", "atbottomedge", "bottom", "edge"]
    );
}
