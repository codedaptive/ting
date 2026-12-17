// codechi:test zit
use super::conditional_groups::conditional_groups;
use crate::preparse::conditional_group::ConditionalGroup;

fn groups(s: &str) -> Vec<ConditionalGroup> {
    conditional_groups(&s.encode_utf16().collect::<Vec<u16>>())
}

fn group(bounds: &[usize], nested: &[bool]) -> ConditionalGroup {
    ConditionalGroup { bounds: bounds.to_vec(), nested: nested.to_vec() }
}

#[test]
fn a_group_records_its_directives_and_branches() {
    assert_eq!(groups("{$IFDEF A}x{$ELSE}y{$ENDIF}"), vec![group(&[0, 10, 11, 18, 19, 27], &[false, false])]);
}

#[test]
fn groups_come_innermost_first_and_mark_the_branch_holding_one() {
    assert_eq!(
        groups("{$IF A}{$IFDEF B}{$ENDIF}{$ENDIF}"),
        vec![group(&[7, 17, 17, 25], &[false]), group(&[0, 7, 25, 33], &[true])]
    );
}

#[test]
fn directive_names_are_read_without_case() {
    assert_eq!(groups("{$if A}{$elseif B}{$ifend}"), vec![group(&[0, 7, 7, 18, 18, 26], &[false, false])]);
}

#[test]
fn directives_in_strings_and_paren_star_comments_do_not_count() {
    assert_eq!(groups("'{$IFDEF A}' (*$IFDEF B*) {$ENDIF}"), vec![]);
}

#[test]
fn an_unclosed_group_and_other_directives_are_left_out() {
    assert_eq!(groups("{$IFDEF A} {$R *.res} x"), vec![]);
    assert_eq!(groups("{$IFDEFX}{$ENDIF}"), vec![]);
}
