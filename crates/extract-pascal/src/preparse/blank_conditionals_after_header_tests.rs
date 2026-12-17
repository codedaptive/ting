// codechi:test zit
use std::collections::HashMap;

use super::blank_conditionals_after_header::blank_conditionals_after_header;
use crate::preparse::conditional_group::ConditionalGroup;
use crate::preparse::conditional_groups::conditional_groups;

fn blank(s: &str, i: usize) -> Vec<(usize, usize)> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let groups = conditional_groups(&units);
    let group_at: HashMap<usize, &ConditionalGroup> = groups.iter().map(|g| (g.bounds[0], g)).collect();
    let mut ranges = Vec::new();
    blank_conditionals_after_header(&units, i, &group_at, &mut ranges);
    ranges
}

#[test]
fn a_conditional_of_locals_after_a_header_has_its_directives_ranged() {
    assert_eq!(blank("; {$IFDEF L}var C: Byte;{$ENDIF} begin", 1), vec![(2, 12), (24, 32)]);
}

#[test]
fn hints_before_and_inside_the_conditional_are_read_past() {
    assert_eq!(blank(" inline; {$IFDEF X}overload;{$ENDIF}", 0), vec![(9, 19), (28, 36)]);
}

#[test]
fn a_conditional_whose_branches_are_all_bodies_is_left_alone() {
    assert_eq!(blank(" {$IFDEF A}begin end;{$ELSE}begin end;{$ENDIF}", 0), vec![]);
}

#[test]
fn a_conditional_nested_at_the_start_of_one_is_ranged_too() {
    assert_eq!(
        blank(" {$IFDEF A}{$IFDEF B}var E: P;{$ENDIF}{$ENDIF} begin", 0),
        vec![(1, 11), (38, 46), (11, 21), (30, 38)]
    );
}

#[test]
fn code_that_is_no_hint_ends_the_scan() {
    assert_eq!(blank(" begin {$IFDEF A}X;{$ENDIF}", 0), vec![]);
}
