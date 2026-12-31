// codechi:test zut
//! The bracket that closes a type-parameter list.

use super::matching_bracket::matching_bracket;

#[test]
fn angle_lists_nest_and_skip_arrows() {
    assert_eq!(matching_bracket("<A, B<C>> x", 0), Some(8));
    assert_eq!(matching_bracket("<T: Fn(i32) -> i32> x", 0), Some(18));
    assert_eq!(matching_bracket("<T: Fn() => U> x", 0), Some(13));
}

#[test]
fn square_lists_ignore_angle_brackets() {
    assert_eq!(matching_bracket("[A, B >: A] x", 0), Some(10));
    assert_eq!(matching_bracket("[A <: AnyRef] x", 0), Some(12));
}

#[test]
fn an_unclosed_list_or_a_body_start_ends_the_search() {
    assert_eq!(matching_bracket("<T", 0), None);
    assert_eq!(matching_bracket("<T { >", 0), None);
    assert_eq!(matching_bracket("<T; >", 0), None);
}
