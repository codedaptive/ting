// codechi:test zit
use std::collections::HashMap;

use super::scan_declaration::scan_declaration;
use crate::preparse::conditional_group::ConditionalGroup;
use crate::preparse::conditional_groups::conditional_groups;

type Words = Vec<(usize, usize, &'static str)>;

/// Scans the word from `i` to `e` of `s`, with `s`'s conditional groups.
fn scan(s: &str, i: usize, e: usize) -> (Option<usize>, Vec<(usize, usize)>, Words) {
    let units: Vec<u16> = s.encode_utf16().collect();
    let groups = conditional_groups(&units);
    let group_at: HashMap<usize, &ConditionalGroup> = groups.iter().map(|g| (g.bounds[0], g)).collect();
    let (mut ranges, mut words) = (Vec::new(), Vec::new());
    let resume = scan_declaration(&units, i, e, &group_at, &mut ranges, &mut words);
    (resume, ranges, words)
}

#[test]
fn a_routine_header_ranges_its_parameter_attributes() {
    assert_eq!(scan("procedure P([ref] A: T);", 0, 9), (Some(23), vec![(12, 17)], vec![]));
}

#[test]
fn a_routine_header_ranges_the_conditional_after_it() {
    assert_eq!(scan("procedure P; {$IFDEF L}var C: Byte;{$ENDIF}", 0, 9), (Some(9), vec![(13, 23), (35, 43)], vec![]));
}

#[test]
fn operator_starts_a_header_only_after_class() {
    assert_eq!(scan("Operator([1, 2])", 0, 8), (None, vec![], vec![]));
    assert_eq!(scan("class operator Add(A: T)", 6, 14), (Some(24), vec![], vec![]));
}

#[test]
fn property_record_and_for_go_to_their_scans() {
    assert_eq!(scan("property X;", 0, 8), (Some(11), vec![(0, 11)], vec![]));
    assert_eq!(scan("A: record X: T; end;", 3, 9), (Some(19), vec![(9, 19)], vec![(3, 9, "string")]));
    assert_eq!(scan("FOR var X in L", 0, 3), (Some(10), vec![(4, 7)], vec![]));
}

#[test]
fn other_words_are_no_declaration() {
    assert_eq!(scan("Begin", 0, 5), (None, vec![], vec![]));
    assert_eq!(scan("procedures", 0, 10), (None, vec![], vec![]));
}
