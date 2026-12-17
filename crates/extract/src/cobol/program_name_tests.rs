// codechi:test rit
use super::program_name;
use super::test_support::{with_first, PROGRAM, WRITES};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_the_program_id_unquoted() {
    assert_eq!(with_first(PROGRAM, "program_definition", |p| program_name(p, WalkSource::utf8(PROGRAM))), Some("TESTPROG"));
    assert_eq!(with_first(WRITES, "program_definition", |p| program_name(p, WalkSource::utf8(WRITES))), Some("QPROG"));
}

#[test]
fn zut_none_without_an_identification_division() {
    let copybook = "       EDIT-DATE.\n           CONTINUE.\n";
    assert_eq!(with_first(copybook, "copybook_fragment", |f| program_name(f, WalkSource::utf8(copybook))), None);
}
