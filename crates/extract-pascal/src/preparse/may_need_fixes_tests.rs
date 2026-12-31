// codechi:test zut
use super::may_need_fixes::may_need_fixes;

fn may(s: &str) -> bool {
    may_need_fixes(&s.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn plain_code_needs_nothing() {
    assert!(!may("unit A; interface implementation begin X := 1; end."));
    assert!(!may("{ $R } forvar raised _goto records"));
}

#[test]
fn a_directive_or_a_bracket_may() {
    assert!(may("{$R *.res}"));
    assert!(may("A[1]"));
}

#[test]
fn the_words_match_whole_and_without_case() {
    for s in ["PROPERTY X;", "x: Record", "except raise; end", "goto quit"] {
        assert!(may(s), "{s}");
    }
}

#[test]
fn a_non_ascii_letter_is_a_word_boundary() {
    // Without the `u` flag `\w` is ASCII, so `é` bounds the word.
    assert!(may("éraise"));
    assert!(may("recordé"));
}

#[test]
fn for_var_takes_any_javascript_whitespace_between() {
    assert!(may("For\t\u{A0}\u{FEFF}Var X in L"));
    assert!(!may("for var_x in L"));
    assert!(!may("for ; var"));
    assert!(!may("for\u{85}var"));
}
