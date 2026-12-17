// codechi:test zut
use super::routine_name_end::routine_name_end;

fn end(s: &str) -> usize {
    routine_name_end(&s.encode_utf16().collect::<Vec<u16>>(), 0)
}

#[test]
fn a_plain_and_a_dotted_name_end_after_their_last_part() {
    assert_eq!(end(" Name(A)"), 5);
    assert_eq!(end(" TFoo . Bar;"), 11);
}

#[test]
fn generic_parameter_lists_belong_to_the_name() {
    assert_eq!(end(" TFoo<T>.Bar<U>(X)"), 15);
    assert_eq!(end(" Get<T: class, constructor>: T"), 27);
}

#[test]
fn a_less_than_meeting_a_parenthesis_is_no_generic_list() {
    assert_eq!(end(" A<(B)"), 2);
}

#[test]
fn no_name_gives_the_index_after_trivia() {
    assert_eq!(end(" (A) of object"), 1);
}
