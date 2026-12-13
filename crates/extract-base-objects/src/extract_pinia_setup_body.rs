//! Pinia setup actions are top-level function declarations and function-valued local declarators.

use ::shared::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;
use extract_base_symbols::extract_callable;

pub(crate) fn extract_pinia_setup_body(ctx: &mut ExtractorContext, function: Node) {
    let Some(body) = function.child_by_field_name("body").filter(|n| n.kind() == "statement_block") else {
        return;
    };
    for statement in body.named_children(&mut body.walk()) {
        if statement.kind() == "function_declaration" {
            extract_callable(ctx, statement, NodeKind::Function, None);
            continue;
        }
        if !ctx.extractor.variable_types().contains(&statement.kind()) {
            continue;
        }
        for decl in statement
            .named_children(&mut statement.walk())
            .filter(|n| n.kind() == "variable_declarator")
        {
            if let Some(function) = decl
                .child_by_field_name("value")
                .filter(|n| matches!(n.kind(), "arrow_function" | "function_expression"))
            {
                extract_callable(ctx, function, NodeKind::Function, None);
            }
        }
    }
}
