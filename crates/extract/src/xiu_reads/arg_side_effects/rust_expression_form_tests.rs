// codechi:test zit
//! Tests for `rust_expression_form`.

use super::expression_form::ExpressionForm::{self, Effectful, Field, Operands, Plain};
use super::rust_expression_form::rust_expression_form;

#[test]
fn rust_expression_form_sorts_kinds_by_spec_rule_64_reason_5() {
    let rows: [(&str, ExpressionForm); 9] = [
        ("integer_literal", Plain),
        ("unit_expression", Plain),
        ("scoped_identifier", Plain),
        ("reference_expression", Operands),
        ("range_expression", Operands),
        ("type_cast_expression", Field("value")),
        ("call_expression", Effectful),
        ("macro_invocation", Effectful),
        ("closure_expression", Effectful),
    ];
    for (kind, expected) in rows {
        assert_eq!(rust_expression_form(kind), expected, "{kind}");
    }
}
