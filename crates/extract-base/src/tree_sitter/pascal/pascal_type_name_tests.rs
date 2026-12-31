// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};

const VARS: &str = "program P;\nvar\n  A: TFoo;\n  B: Sys.TFoo;\n  C: TList<Integer>;\n  D: ^TFoo;\n  E: array of Integer;\n  F: procedure of object;\nbegin\nend.";

fn declared_type(nth: usize) -> Option<String> {
    with_pascal(VARS, |ctx, root| {
        let declared = find(root, "declVar", nth).child_by_field_name("type");
        ctx.pascal_type_name(declared)
    })
}

// tree-sitter.ts:9449-9458: `TFoo`, `Sys.TFoo` and `TList<T>` stand for TFoo, TFoo and TList.
#[test]
fn a_plain_dotted_or_generic_type_names_its_class() {
    assert_eq!(declared_type(0).as_deref(), Some("TFoo"));
    assert_eq!(declared_type(1).as_deref(), Some("TFoo"));
    assert_eq!(declared_type(2).as_deref(), Some("TList"));
}

// A pointer, an array and a routine type are no `typeref` to a single name.
#[test]
fn a_pointer_array_or_routine_type_names_nothing() {
    assert_eq!(declared_type(3), None);
    assert_eq!(declared_type(4), None);
    assert_eq!(declared_type(5), None);
}

// The `typeref` itself (an inline `var X: TFoo`'s type) reads the same as the `type` around it.
#[test]
fn a_typeref_reads_as_the_type_around_it() {
    let name = with_pascal(VARS, |ctx, root| ctx.pascal_type_name(Some(find(root, "typeref", 0))));
    assert_eq!(name.as_deref(), Some("TFoo"));
    assert_eq!(with_pascal(VARS, |ctx, _| ctx.pascal_type_name(None)), None);
}
