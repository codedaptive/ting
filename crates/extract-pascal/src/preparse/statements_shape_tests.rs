// codechi:test zit
use super::statements_shape::statements_shape;
use crate::preparse::shape::Shape;

fn shape(s: &str, bare: bool) -> Shape {
    let units: Vec<u16> = s.encode_utf16().collect();
    statements_shape(&units, 0, units.len(), bare)
}

#[test]
fn assignments_and_calls_are_statements() {
    assert_eq!(shape(" A := 1 ", false), Shape::Statements);
    assert_eq!(shape(" A := 1; ", false), Shape::StatementsSemi);
    assert_eq!(shape(" Foo.Bar(X); ", false), Shape::StatementsSemi);
    assert_eq!(shape(" while A do Inc(N); ", false), Shape::StatementsSemi);
}

#[test]
fn closed_blocks_are_statements() {
    assert_eq!(shape(" begin X; end; ", false), Shape::StatementsSemi);
    assert_eq!(shape(" repeat X; until A ", false), Shape::Statements);
}

#[test]
fn a_lone_name_is_a_statement_only_when_bare() {
    assert_eq!(shape(" Exit ", true), Shape::Statements);
    assert_eq!(shape(" Exit ", false), Shape::NotStatements);
    assert_eq!(shape(" List.Clear; ", true), Shape::StatementsSemi);
    assert_eq!(shape(" List.Clear; ", false), Shape::NotStatements);
}

#[test]
fn no_code_is_empty() {
    assert_eq!(shape("  { note } // x\n", false), Shape::Empty);
}

#[test]
fn heads_unbalanced_code_and_types_are_not_statements() {
    assert_eq!(shape(" if A then ", false), Shape::NotStatements);
    assert_eq!(shape(" end ", false), Shape::NotStatements);
    assert_eq!(shape(" A) ", false), Shape::NotStatements);
    assert_eq!(shape(" begin X; ", false), Shape::NotStatements);
    assert_eq!(shape(" TFoo = record ", true), Shape::NotStatements);
    assert_eq!(shape(" 'x' ", true), Shape::NotStatements);
    assert_eq!(shape(" A := B and ", false), Shape::NotStatements);
}
