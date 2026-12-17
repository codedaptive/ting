// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};

const VARS: &str = "program P;\nvar\n  A: TFoo;\n  E: array of Integer;\n  F: procedure of object;\n  G: reference to function: Integer;\nbegin\nend.";

fn local_type(nth: usize) -> Option<String> {
    with_pascal(VARS, |ctx, root| {
        let declared = find(root, "declVar", nth).child_by_field_name("type");
        ctx.pascal_local_type_name(declared)
    })
}

// tree-sitter.ts:798-804, 9402-9406: a routine type written out is PASCAL_ROUTINE_TYPE, `procedure`.
#[test]
fn a_routine_type_written_out_is_procedure() {
    assert_eq!(local_type(2).as_deref(), Some("procedure"));
    assert_eq!(local_type(3).as_deref(), Some("procedure"));
}

#[test]
fn any_other_type_reads_as_pascal_type_name_reads_it() {
    assert_eq!(local_type(0).as_deref(), Some("TFoo"));
    assert_eq!(local_type(1), None);
}
