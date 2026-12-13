//! One file section's rendered length, the fork's measure for a non-empty body: header, blank-line pair, body, and the fence around the language tag.
use ::search::search::js_length;
pub fn section_cost(header: &str, body: &str, language: usize) -> usize {
    js_length(header) + 2 + js_length(body) + language + 11
}
