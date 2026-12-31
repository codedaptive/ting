// codechi:test rit
use super::end_line_of;
use super::test_support::{with_first, PROGRAM};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_the_one_based_last_line() {
    assert_eq!(with_first(PROGRAM, "procedure_division", |n| end_line_of(n, &WalkSource::utf8(PROGRAM))), 19);
    assert_eq!(with_first(PROGRAM, "copy_statement", |n| end_line_of(n, &WalkSource::utf8(PROGRAM))), 9);
}
