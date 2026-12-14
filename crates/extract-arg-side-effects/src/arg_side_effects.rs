//! `arg_side_effects`: which arguments of one Rust or Python call have side effects (SPEC rule 64, reason 5).

use super::expression_form::ExpressionForm;
use super::find_call::find_call;
use super::python_expression_form::python_expression_form;
use super::rust_expression_form::rust_expression_form;
use super::side_effect_free::side_effect_free;
use super::{ArgSideEffectsAnswer, CallPosition};
use extract_xiu::utf16_column;
use extract_xiu::xiu_tree;
use ::shared_model::Language;
use ::tree_sitter::Node;

/// For the call in `content` whose called name spans `call`, one flag per argument, `true` when it has side
/// effects by SPEC rule 64(5); `NoCall` when no call's name spans `call`, `Unsupported` for a language other than
/// Rust or Python. A call whose arguments cannot be read answers one flag, `true`: its argument list is absent, or
/// the call holds a parse error (an ERROR or MISSING node) anywhere after the called name, between the name and its
/// argument list or inside the list. Comments and Rust attributes in the argument list are not arguments; a Python
/// call whose argument is a bare generator expression has that one argument.
pub fn arg_side_effects(content: &str, language: Language, call: CallPosition) -> ArgSideEffectsAnswer {
    let (call_kind, form): (&str, fn(&str) -> ExpressionForm) = match language {
        Language::Rust => ("call_expression", rust_expression_form),
        Language::Python => ("call", python_expression_form),
        _ => return ArgSideEffectsAnswer::Unsupported,
    };
    let Some(tree) = xiu_tree(content, language) else {
        return ArgSideEffectsAnswer::Unsupported;
    };
    let Some(found) = find_call(&tree, content, call_kind, call) else {
        return ArgSideEffectsAnswer::NoCall;
    };
    if parse_error_after_name(found, content, call) {
        return ArgSideEffectsAnswer::Args(vec![true]);
    }
    let Some(arguments) = found.child_by_field_name("arguments") else {
        return ArgSideEffectsAnswer::Args(vec![true]);
    };
    if arguments.kind() == "generator_expression" {
        return ArgSideEffectsAnswer::Args(vec![!side_effect_free(arguments, form)]);
    }
    let flags = arguments
        .named_children(&mut arguments.walk())
        .filter(|argument| !argument.is_extra() && argument.kind() != "attribute_item")
        .map(|argument| !side_effect_free(argument, form))
        .collect();
    ArgSideEffectsAnswer::Args(flags)
}

/// True when `node` is, or holds, an ERROR or MISSING node starting at or after the end of the called name at
/// `call`. A parse error before the name (in a receiver or path) leaves the argument list readable.
fn parse_error_after_name(node: Node, content: &str, call: CallPosition) -> bool {
    let after_name = || {
        let line = node.start_position().row + 1;
        let starts = ::kernel::textutil::line_starts(content);
        line > call.line as usize
            || (line == call.line as usize && utf16_column(content, &starts, node.start_byte()) >= call.end_col)
    };
    node.has_error()
        && (((node.is_error() || node.is_missing()) && after_name())
            || node.children(&mut node.walk()).any(|child| parse_error_after_name(child, content, call)))
}
