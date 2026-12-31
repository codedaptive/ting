// codechi:test zit
//! Tests for `python_expression_form`.

use super::expression_form::ExpressionForm::{self, Effectful, Field, Operands, Plain};
use super::python_expression_form::python_expression_form;

#[test]
fn python_expression_form_sorts_kinds_by_spec_rule_64_reason_5() {
    let rows: [(&str, ExpressionForm); 9] = [
        ("none", Plain),
        ("ellipsis", Plain),
        ("string_content", Plain),
        ("interpolation", Operands),
        ("not_operator", Operands),
        ("keyword_argument", Field("value")),
        ("named_expression", Effectful),
        ("lambda", Effectful),
        ("await", Effectful),
    ];
    for (kind, expected) in rows {
        assert_eq!(python_expression_form(kind), expected, "{kind}");
    }
}
