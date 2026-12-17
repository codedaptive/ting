// codechi:test zut
use super::generic_args::strip_generic_args;

#[test]
fn argument_lists_go_one_level_of_nesting_included() {
    assert_eq!(strip_generic_args("Result<Success>"), "Result");
    assert_eq!(
        strip_generic_args("Store<Key, [Value]>.Entry"),
        "Store.Entry"
    );
    assert_eq!(strip_generic_args("A<B<C>, D>"), "A");
    assert_eq!(strip_generic_args("Plain"), "Plain");
}
