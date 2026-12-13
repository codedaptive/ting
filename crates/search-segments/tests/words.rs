//! `extract_segment_search_words`: the fork's `__tests__/identifier-segments.test.ts` (extractSegmentSearchWords).

use search_segments::extract_segment_search_words;

#[test]
fn does_not_invent_segments_for_plain_prose() {
    let words = extract_segment_search_words("how does checkout work");
    assert!(words.contains(&"checkout".to_string()));
    assert!(!words.contains(&"check".to_string()));
}

#[test]
fn orders_prose_words_before_segments() {
    assert_eq!(
        extract_segment_search_words("trace atBottomEdge"),
        vec!["trace", "atbottomedge", "bottom", "edge"]
    );
}
