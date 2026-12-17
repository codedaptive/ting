// codechi:test zut
use super::go_closing;

#[test]
fn finds_the_matching_bracket_across_kinds() {
    // Fork name-matcher.ts:3530-3538.
    assert_eq!(go_closing("(a[b]{c})", 0), 8);
    assert_eq!(go_closing("x(a)(b)", 4), 6);
}

#[test]
fn unclosed_runs_to_the_end() {
    assert_eq!(go_closing("(a(b)", 0), 5);
}
