// codechi:test zit
use std::collections::HashMap;

use super::scan_source::scan_source;
use crate::preparse::conditional_group::ConditionalGroup;
use crate::preparse::conditional_groups::conditional_groups;

type Words = Vec<(usize, usize, &'static str)>;

fn scan(s: &str) -> (Vec<(usize, usize)>, Words, Vec<(usize, bool)>) {
    let units: Vec<u16> = s.encode_utf16().collect();
    let groups = conditional_groups(&units);
    let group_at: HashMap<usize, &ConditionalGroup> = groups.iter().map(|g| (g.bounds[0], g)).collect();
    let (mut ranges, mut words) = (Vec::new(), Vec::new());
    let mut label: Vec<(usize, bool)> = scan_source(&units, &group_at, &mut ranges, &mut words).into_iter().collect();
    label.sort();
    (ranges, words, label)
}

#[test]
fn a_reraise_before_a_semicolon_or_else_is_ranged() {
    // "raise;" at 7..12, "raise else" at 21..26.
    assert_eq!(scan("except raise; end; x raise else").0, vec![(7, 12), (21, 26)]);
}

#[test]
fn a_reraise_before_end_becomes_a_semicolon() {
    assert_eq!(scan("else raise end").1, vec![(5, 10, ";")]);
}

#[test]
fn a_reraise_with_an_exception_is_left_alone() {
    assert_eq!(scan("raise E.Create('x'); end"), (vec![], vec![], vec![]));
}

#[test]
fn a_label_ending_its_block_is_ranged_through_its_colon() {
    assert_eq!(scan("quit :\n end;").0, vec![(0, 6)]);
    assert_eq!(scan("@z: end").0, vec![]);
    assert_eq!(scan("x := end").0, vec![]);
    assert_eq!(scan("x: Integer").0, vec![]);
}

#[test]
fn a_group_after_a_case_label_or_then_is_marked() {
    let (_, _, label) = scan("1: {$IFDEF A}X;{$ENDIF} if B then {$IFDEF C}Y;{$ENDIF}");
    assert_eq!(label, vec![(3, true), (34, false)]);
}

#[test]
fn a_group_after_a_declaration_or_other_token_is_not_marked() {
    assert_eq!(scan("X; {$IFDEF A}Y;{$ENDIF}").2, vec![]);
    assert_eq!(scan("property X; {$IFDEF A}Y;{$ENDIF}").2, vec![]);
}
