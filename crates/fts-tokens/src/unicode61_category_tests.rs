// codechi:test zut
//! `unicode61_category`. The full sweep against SQLite is crates/tessera/tests/validation/tools/search_fts5_oracle.rs; these pin the numbering.

use super::unicode61_category::unicode61_category;

#[test]
fn ascii_letters_digits_and_punctuation_get_their_categories() {
    assert_eq!(unicode61_category('a' as u32), 5); // Ll
    assert_eq!(unicode61_category('Z' as u32), 9); // Lu
    assert_eq!(unicode61_category('7' as u32), 13); // Nd
    assert_eq!(unicode61_category(' ' as u32), 29); // Zs
    assert_eq!(unicode61_category('_' as u32), 16); // Pc
    assert_eq!(unicode61_category('-' as u32), 17); // Pd
    assert_eq!(unicode61_category('\n' as u32), 1); // Cc
}

#[test]
fn alternating_case_runs_give_upper_then_lower() {
    // U+0100 `Ā` and U+0101 `ā` sit in one run of category 30.
    assert_eq!(unicode61_category(0x0100), 9);
    assert_eq!(unicode61_category(0x0101), 5);
}

#[test]
fn marks_private_use_and_uncovered_code_points() {
    assert_eq!(unicode61_category(0x0301), 12); // Mn
    assert_eq!(unicode61_category(0xE000), 31); // Co
    assert_eq!(unicode61_category(0x30000 + 0x1234), 0); // plane 3 holds no runs
    assert_eq!(unicode61_category(0x10_0000), 0); // from U+100000 on, always 0
}
