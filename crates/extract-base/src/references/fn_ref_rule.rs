//! Candidate container dispatch from f2b04c92 function-ref.ts; absent languages have no rules.

use crate::references::CaptureMode;
use ::shared_model::Language;

pub fn fn_ref_rule(language: Language, kind: &str) -> Option<(CaptureMode, Option<&'static str>)> {
    use ::shared_model::language::Language::*;
    use CaptureMode::*;
    let rules: &[(&str, CaptureMode, Option<&str>)] = match language {
        Typescript | Tsx | Javascript | Jsx => &[
            ("arguments", Args, None),
            ("assignment_expression", Rhs, Some("right")),
            ("variable_declarator", Varinit, Some("value")),
            ("pair", Value, Some("value")),
            ("array", List, None),
            ("jsx_expression", List, None),
            ("object", List, None),
        ],
        C | Cpp | Objc => &[
            ("argument_list", Args, None),
            ("assignment_expression", Rhs, Some("right")),
            ("init_declarator", Varinit, Some("value")),
            ("initializer_list", List, None),
            ("initializer_pair", Value, Some("value")),
        ],
        Python => &[
            ("argument_list", Args, None),
            ("assignment", Rhs, Some("right")),
            ("keyword_argument", Value, Some("value")),
            ("pair", Value, Some("value")),
            ("list", List, None),
            ("return_statement", List, None),
        ],
        Go => &[
            ("argument_list", Args, None),
            ("assignment_statement", Rhs, Some("right")),
            ("short_var_declaration", Rhs, Some("right")),
            ("var_spec", Varinit, Some("value")),
            ("keyed_element", Value, None),
            ("literal_value", List, None),
        ],
        Rust => &[
            ("arguments", Args, None),
            ("assignment_expression", Rhs, Some("right")),
            ("field_initializer", Value, Some("value")),
            ("array_expression", List, None),
            ("static_item", Varinit, Some("value")),
            ("let_declaration", Varinit, Some("value")),
        ],
        Java => &[
            ("argument_list", Args, None),
            ("assignment_expression", Rhs, Some("right")),
            ("variable_declarator", Varinit, Some("value")),
        ],
        Kotlin => &[("value_arguments", Args, None), ("assignment", Rhs, None)],
        Csharp => &[
            ("argument_list", Args, None),
            ("assignment_expression", Rhs, Some("right")),
            ("initializer_expression", List, None),
            ("variable_declarator", Varinit, None),
        ],
        Php => &[("arguments", Args, None)],
        Ruby => &[("argument_list", Args, None), ("pair", Value, Some("value"))],
        Swift => &[
            ("value_arguments", Args, None),
            ("assignment", Rhs, Some("result")),
            ("array_literal", List, None),
            ("property_declaration", Varinit, Some("value")),
        ],
        Scala => &[
            ("arguments", Args, None),
            ("assignment_expression", Rhs, Some("right")),
            ("val_definition", Varinit, Some("value")),
        ],
        Dart => &[
            ("arguments", Args, None),
            ("assignment_expression", Rhs, Some("right")),
            ("pair", Value, Some("value")),
            ("list_literal", List, None),
            ("static_final_declaration", Varinit, None),
        ],
        Lua | Luau => &[
            ("arguments", Args, None),
            ("assignment_statement", Rhs, None),
            ("field", Value, Some("value")),
        ],
        Pascal => &[("exprArgs", Args, None), ("assignment", Rhs, Some("rhs"))],
        _ => &[],
    };
    rules.iter().find(|rule| rule.0 == kind).map(|rule| (rule.1, rule.2))
}
