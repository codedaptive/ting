// codechi:test zut
//! Byte-indexed line attribution (fork 4fdda779, synth-utils.ts:makeLineAt).

use super::make_line_at;

#[test]
fn counts_only_newlines_strictly_before_the_index() {
    let line_at = make_line_at("a\nbc\n\nd", 10);
    assert_eq!(line_at(0), 10);
    assert_eq!(line_at(1), 10);
    assert_eq!(line_at(2), 11);
    assert_eq!(line_at(4), 11);
    assert_eq!(line_at(5), 12);
    assert_eq!(line_at(6), 13);
    assert_eq!(line_at(100), 13);
    assert_eq!(line_at(2), 11);
}

#[test]
fn empty_and_newline_free_sources_stay_on_the_base_line() {
    assert_eq!(make_line_at("", 7)(0), 7);
    assert_eq!(make_line_at("plain", 3)(100), 3);
}

#[test]
fn indices_are_bytes_and_cr_is_not_a_newline() {
    let line_at = make_line_at("é\r\n🙂\n", 1);
    assert_eq!(line_at(2), 1);
    assert_eq!(line_at(3), 1);
    assert_eq!(line_at(4), 2);
    assert_eq!(line_at(8), 2);
    assert_eq!(line_at(9), 3);
}
