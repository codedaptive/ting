//! `python_expression_form`: the `ExpressionForm` of each kind of the Python grammar's argument expressions.

use super::expression_form::ExpressionForm;

/// The form of a Python node kind: literals (`...`, `None`, `True` and `False` among them), names and a string's
/// fixed pieces are plain; attributes, subscripts, slices, operators, splats and strings with their interpolations
/// are operators over their operands; a keyword argument is judged by its `value`; every other kind is effectful.
pub(super) fn python_expression_form(kind: &str) -> ExpressionForm {
    match kind {
        "integer" | "float" | "true" | "false" | "none" | "ellipsis" | "identifier" | "string_start"
        | "string_content" | "string_end" | "escape_sequence" | "escape_interpolation" | "type_conversion" => {
            ExpressionForm::Plain
        }
        "string" | "concatenated_string" | "interpolation" | "format_specifier" | "format_expression"
        | "attribute" | "subscript" | "slice" | "unary_operator" | "binary_operator" | "comparison_operator"
        | "boolean_operator" | "not_operator" | "parenthesized_expression" | "list_splat" | "dictionary_splat" => {
            ExpressionForm::Operands
        }
        "keyword_argument" => ExpressionForm::Field("value"),
        _ => ExpressionForm::Effectful,
    }
}
