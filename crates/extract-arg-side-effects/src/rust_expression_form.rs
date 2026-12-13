//! `rust_expression_form`: the `ExpressionForm` of each kind of the Rust grammar's argument expressions.

use super::expression_form::ExpressionForm;

/// The form of a Rust node kind: literals (`()` among them), names, paths, field names and `mut` are plain; field,
/// index, borrow, unary, binary, range and parenthesized expressions are operators over their operands; a cast is
/// judged by its `value`, since its type is no expression; every other kind is effectful.
pub(super) fn rust_expression_form(kind: &str) -> ExpressionForm {
    match kind {
        "integer_literal" | "float_literal" | "string_literal" | "raw_string_literal" | "char_literal"
        | "boolean_literal" | "negative_literal" | "identifier" | "self" | "scoped_identifier"
        | "field_identifier" | "mutable_specifier" | "unit_expression" => ExpressionForm::Plain,
        "field_expression" | "index_expression" | "reference_expression" | "unary_expression"
        | "binary_expression" | "range_expression" | "parenthesized_expression" => ExpressionForm::Operands,
        "type_cast_expression" => ExpressionForm::Field("value"),
        _ => ExpressionForm::Effectful,
    }
}
