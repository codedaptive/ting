// codechi:test zut
use super::section_cost;

#[test]
fn ascii_header_and_body_include_all_section_costs() {
    // Header: 24 UTF-16 units; body: 9. 24 + 2 + 9 + 4 + 11 = 50.
    assert_eq!(section_cost("**`a.rs`** — x(function)", "fn x() {}", 4), 50);
}

#[test]
fn non_ascii_body_is_counted_in_utf16_units_not_bytes() {
    // Header: 1 unit; body: 3 units (emoji 2, é 1), 6 bytes. 1 + 2 + 3 + 4 + 11 = 21.
    assert_eq!(section_cost("h", "😀é", 4), 21);
}

#[test]
fn empty_body_still_includes_language_and_fence_cost() {
    // Header: 1 unit; body: 0. 1 + 2 + 0 + 4 + 11 = 18.
    assert_eq!(section_cost("h", "", 4), 18);
}
