// codechi:test zit
use std::collections::HashMap;

use super::wrap_alternative_statements::wrap_alternative_statements;
use crate::preparse::conditional_groups::conditional_groups;

/// The words written for `s`, whose group at `at` comes after a case label when `after_label`.
fn wrap(s: &str, at: usize, after_label: bool, ranges: &[(usize, usize)]) -> Vec<(usize, usize, &'static str)> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let label = HashMap::from([(at, after_label)]);
    let mut words = Vec::new();
    wrap_alternative_statements(&units, &conditional_groups(&units), &label, ranges, &mut words);
    words
}

// "X: {$IFDEF U}begin A; end;{$ELSE}Inc(N);{$ENDIF}": the group's directives sit at 3..13, 26..33 and 40..48.
const CASE_ARM: &str = "X: {$IFDEF U}begin A; end;{$ELSE}Inc(N);{$ENDIF}";

#[test]
fn branches_after_a_case_label_become_one_block() {
    assert_eq!(wrap(CASE_ARM, 3, true, &[]), vec![(3, 13, "begin"), (26, 33, ";"), (40, 48, "end;")]);
}

#[test]
fn branches_after_then_wrap_only_when_one_before_the_last_lacks_its_semicolon() {
    // "then {$IFDEF X}A := 1{$ELSE}A := 2{$ENDIF} else": directives at 5..15, 21..28 and 34..42.
    let s = "then {$IFDEF X}A := 1{$ELSE}A := 2{$ENDIF} else";
    assert_eq!(wrap(s, 5, false, &[]), vec![(5, 15, "begin"), (21, 28, ";"), (34, 42, "end")]);
    assert_eq!(wrap("then {$IFDEF X}A := 1;{$ELSE}A := 2{$ENDIF}", 5, false, &[]), vec![]);
}

#[test]
fn groups_not_in_a_statement_position_are_left_alone() {
    assert_eq!(wrap(CASE_ARM, 0, true, &[]), vec![]);
}

#[test]
fn a_group_overlapping_a_range_is_left_alone() {
    assert_eq!(wrap(CASE_ARM, 3, true, &[(30, 31)]), vec![]);
}

#[test]
fn a_branch_that_is_no_statements_or_a_single_filled_branch_is_left_alone() {
    assert_eq!(wrap("X: {$IFDEF U}if A then{$ELSE}B;{$ENDIF}", 3, true, &[]), vec![]);
    assert_eq!(wrap("X: {$IFDEF U}A := 1;{$ELSE}{$ENDIF}", 3, true, &[]), vec![]);
}

#[test]
fn an_opening_directive_broken_across_lines_is_left_alone() {
    assert_eq!(wrap("X: {$IF U}A := 1;{$ELSE}B := 2;{$ENDIF}", 3, true, &[]).len(), 3);
    assert_eq!(wrap("X: {$IF\nU}A := 1;{$ELSE}B := 2;{$ENDIF}", 3, true, &[]), vec![]);
}
