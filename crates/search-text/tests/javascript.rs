//! Boundaries where Rust and JavaScript would give different search terms or lengths.
use search_text::js_length;

#[test]
fn thresholds_count_utf16_units() {
    assert_eq!(js_length("aé😀"), 4);
}
