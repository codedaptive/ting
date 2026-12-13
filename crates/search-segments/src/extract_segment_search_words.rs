//! `extract_segment_search_words`: the fork's `extractSegmentSearchWords` (identifier-segments.ts).

use std::sync::OnceLock;

use name_segments::split_identifier_segments;
use regex::Regex;

use crate::extract_prose_candidates;

/// The words to look up in the segment vocabulary for a search query: its prose candidates, then the prose
/// candidates among the segments of its camel-humped tokens (a lowercase letter or digit followed by an uppercase
/// letter), so `atBottom` still reaches `bottom`. Plain words and snake_case add no segments: they are already
/// separate runs. Deduplicated, in that order.
pub fn extract_segment_search_words(query: &str) -> Vec<String> {
    static RUN: OnceLock<Regex> = OnceLock::new();
    static HUMP: OnceLock<Regex> = OnceLock::new();
    if query.is_empty() {
        return Vec::new();
    }
    let run_re = RUN.get_or_init(|| Regex::new(r"[\p{L}\p{N}]+").expect("valid regex"));
    let hump = HUMP.get_or_init(|| Regex::new(r"[\p{Ll}\p{N}]\p{Lu}").expect("valid regex"));
    let mut words = extract_prose_candidates(query);
    let mut segments: Vec<String> = Vec::new();
    for run in run_re.find_iter(query) {
        if hump.is_match(run.as_str()) {
            segments.extend(split_identifier_segments(run.as_str()));
        }
    }
    if !segments.is_empty() {
        for w in extract_prose_candidates(&segments.join(" ")) {
            if !words.contains(&w) {
                words.push(w);
            }
        }
    }
    words
}
