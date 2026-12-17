// codechi:test rit
use super::named_children;
use super::test_support::{with_first, PROGRAM};

#[test]
fn zut_named_children_in_order() {
    let kinds = with_first(PROGRAM, "program_definition", |program| {
        named_children(program).iter().map(|c| c.kind()).collect::<Vec<_>>()
    });
    assert_eq!(kinds, ["identification_division", "data_division", "copy_statement", "procedure_division"]);
}
