// codechi:test zut
use super::scan_for_in_variable::scan_for_in_variable;

fn scan(s: &str) -> (usize, Vec<(usize, usize)>) {
    let mut ranges = Vec::new();
    let resume = scan_for_in_variable(&s.encode_utf16().collect::<Vec<u16>>(), 3, &mut ranges);
    (resume, ranges)
}

#[test]
fn an_untyped_inline_variable_ranges_its_var() {
    assert_eq!(scan("for var lItem in AList do"), (14, vec![(4, 7)]));
}

#[test]
fn a_typed_inline_variable_ranges_its_generic_type_whole() {
    assert_eq!(scan("for var H: TPair<string, TList<Integer>> in L do"), (41, vec![(4, 7), (9, 41)]));
}

#[test]
fn a_counting_loop_is_left_alone() {
    assert_eq!(scan("for var i := 0 to N do"), (3, vec![]));
    assert_eq!(scan("for var i: Integer := 0 to N do"), (3, vec![]));
}

#[test]
fn a_type_meeting_a_stop_word_or_an_unopened_close_is_left_alone() {
    assert_eq!(scan("for var i: T do"), (3, vec![]));
    assert_eq!(scan("for var i: T) in L"), (3, vec![]));
}

#[test]
fn no_var_or_no_in_is_left_alone() {
    assert_eq!(scan("for X in L do"), (3, vec![]));
    assert_eq!(scan("for var X;"), (3, vec![]));
    assert_eq!(scan("for var 1 in L"), (3, vec![]));
}
