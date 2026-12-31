// codechi:test zut
use super::scan_parameter_list::scan_parameter_list;

fn scan(s: &str) -> (usize, Vec<(usize, usize)>) {
    let mut ranges = Vec::new();
    let end = scan_parameter_list(&s.encode_utf16().collect::<Vec<u16>>(), 0, &mut ranges);
    (end, ranges)
}

#[test]
fn attributes_before_and_after_a_modifier_are_ranged() {
    assert_eq!(scan("(const [ref] A: Integer; [ref] const B: T)"), (42, vec![(7, 12), (25, 30)]));
}

#[test]
fn attribute_arguments_may_hold_strings_with_brackets() {
    assert_eq!(scan("([X('a)', '')] Q: string)"), (25, vec![(1, 14)]));
}

#[test]
fn a_group_holding_a_semicolon_is_no_attribute() {
    assert_eq!(scan("([A;] X)"), (8, vec![]));
}

#[test]
fn a_group_closed_by_a_parenthesis_is_no_attribute() {
    assert_eq!(scan("([A(] X)"), (8, vec![]));
}

#[test]
fn a_name_that_is_no_modifier_ends_the_prefix() {
    assert_eq!(scan("(A: T; out [ref] B)"), (19, vec![(11, 16)]));
}

#[test]
fn an_unclosed_list_runs_to_the_end() {
    assert_eq!(scan("([ref] A"), (8, vec![(1, 6)]));
}
