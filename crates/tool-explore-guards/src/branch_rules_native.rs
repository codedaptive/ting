use crate::BranchRules;

pub(crate) fn branch_rules_native(language: &str) -> Option<BranchRules> {
    let (boundaries, inline, bindings, blocks): (&[_], &[_], &[_], &[_]) = match language {
        "kotlin" => (
            &[
                "function_declaration",
                "secondary_constructor",
                "class_declaration",
                "class_body",
                "object_declaration",
                "getter",
                "setter",
                "source_file",
            ],
            &["lambda_literal", "anonymous_function"],
            &["property_declaration", "assignment"],
            &["statements", "function_body", "source_file"],
        ),
        "csharp" => (
            &[
                "method_declaration",
                "constructor_declaration",
                "local_function_statement",
                "class_declaration",
                "struct_declaration",
                "record_declaration",
                "interface_declaration",
                "declaration_list",
                "property_declaration",
                "accessor_declaration",
                "compilation_unit",
            ],
            &["lambda_expression", "anonymous_method_expression"],
            &["variable_declarator", "assignment_expression", "equals_value_clause"],
            &["block", "switch_section", "compilation_unit"],
        ),
        "go" => (
            &["function_declaration", "method_declaration", "source_file"],
            &["func_literal"],
            &["short_var_declaration", "var_spec", "assignment_statement", "const_spec"],
            &["block", "expression_case", "default_case", "type_case", "communication_case", "source_file"],
        ),
        "c" | "cpp" | "objc" => (
            &[
                "function_definition",
                "class_specifier",
                "struct_specifier",
                "namespace_definition",
                "translation_unit",
                "field_declaration_list",
            ],
            &["lambda_expression"],
            &["init_declarator", "assignment_expression"],
            &["compound_statement", "case_statement", "translation_unit"],
        ),
        _ => return None,
    };
    Some(BranchRules { boundaries, inline, bindings, blocks })
}
