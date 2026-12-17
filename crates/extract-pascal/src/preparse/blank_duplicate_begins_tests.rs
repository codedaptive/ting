// codechi:test zit
use super::blank_duplicate_begins::blank_duplicate_begins;
use crate::preparse::conditional_groups::conditional_groups;

fn blank(s: &str) -> Vec<(usize, usize)> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let mut ranges = Vec::new();
    blank_duplicate_begins(&units, &conditional_groups(&units), &mut ranges);
    ranges
}

#[test]
fn a_later_branch_opening_the_same_begins_has_them_ranged() {
    assert_eq!(blank("{$IFDEF F}begin X;{$ELSE}begin{$ENDIF}"), vec![(25, 30)]);
}

#[test]
fn an_assembler_branch_beside_a_pascal_one_is_ranged_whole() {
    assert_eq!(blank("{$IFDEF A}asm nop{$ELSE}begin X;{$ENDIF}"), vec![(10, 17)]);
}

#[test]
fn groups_that_do_not_match_are_left_alone() {
    assert_eq!(blank("{$IFDEF A}begin{$ENDIF}"), vec![]);
    assert_eq!(blank("{$IFDEF A}begin{$ELSE}X;{$ENDIF}"), vec![]);
    assert_eq!(blank("{$IFDEF A}begin begin{$ELSE}begin{$ENDIF}"), vec![]);
    assert_eq!(blank("{$IFDEF A}{$IFDEF B}begin{$ENDIF}{$ELSE}begin{$ENDIF}"), vec![]);
}
