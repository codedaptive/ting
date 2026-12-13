use crate::BranchRules;

pub(crate) fn branch_rules_web(language: &str) -> Option<BranchRules> {
    let (boundaries, inline, bindings, blocks): (&[_], &[_], &[_], &[_]) = match language {
        "typescript" | "tsx" | "javascript" | "jsx" => (
            &[
                "function_declaration",
                "method_definition",
                "generator_function_declaration",
                "class_declaration",
                "class_body",
                "class",
                "program",
            ],
            &["arrow_function", "function_expression", "function", "generator_function"],
            &[
                "variable_declarator",
                "assignment_expression",
                "export_statement",
                "public_field_definition",
                "field_definition",
                "lexical_declaration",
            ],
            &["statement_block", "program", "switch_case", "switch_default"],
        ),
        "swift" => (
            &[
                "function_declaration",
                "init_declaration",
                "deinit_declaration",
                "class_declaration",
                "protocol_declaration",
                "computed_property",
                "source_file",
            ],
            &["lambda_literal"],
            &["property_declaration", "assignment"],
            &["statements", "function_body"],
        ),
        "python" => (
            &["function_definition", "class_definition", "module"],
            &["lambda"],
            &["assignment", "augmented_assignment"],
            &["block", "module"],
        ),
        "java" => (
            &[
                "method_declaration",
                "constructor_declaration",
                "class_declaration",
                "class_body",
                "interface_declaration",
                "enum_declaration",
                "record_declaration",
                "program",
            ],
            &["lambda_expression"],
            &["variable_declarator", "assignment_expression", "field_declaration"],
            &["block", "switch_block_statement_group", "program", "constructor_body"],
        ),
        _ => return None,
    };
    Some(BranchRules { boundaries, inline, bindings, blocks })
}
