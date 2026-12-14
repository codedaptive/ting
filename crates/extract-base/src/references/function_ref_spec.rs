//! Per-language value shapes from f2b04c92 function-ref.ts FN_REF_SPECS.

use crate::references::FnRefSpec;
use ::shared_model::Language;

pub fn function_ref_spec(language: Language) -> Option<FnRefSpec> {
    use ::shared_model::language::Language::*;
    let mut spec = FnRefSpec {
        ids: &["identifier"],
        layers: &[],
        unwrap: &[],
        special: &[],
        address_only: false,
        ungated_initializers: false,
    };
    match language {
        Typescript | Tsx | Javascript | Jsx => {
            spec.ids = &["identifier", "shorthand_property_identifier"];
            spec.special = &["member_expression"];
        }
        C | Cpp | Objc => {
            spec.unwrap = &[("pointer_expression", Some("argument"))];
            spec.address_only = language == Cpp;
            spec.ungated_initializers = true;
            if language == Objc {
                spec.special = &["selector_expression"];
            }
        }
        Python => spec.special = &["attribute"],
        Go => {
            spec.layers = &[("literal_element", None), ("expression_list", None)];
            spec.special = &["selector_expression"];
        }
        Rust => {}
        Java => {
            spec.ids = &[];
            spec.special = &["method_reference"];
        }
        Kotlin => {
            spec.ids = &[];
            spec.layers = &[("value_argument", None)];
            spec.special = &["callable_reference", "navigation_expression"];
        }
        Csharp => {
            spec.layers = &[("argument", None)];
            spec.special = &["member_access_expression"];
        }
        Php => {
            spec.ids = &[];
            spec.layers = &[("argument", None)];
            spec.special = &["encapsed_string", "string", "array_creation_expression"];
        }
        Ruby => {
            spec.ids = &[];
            spec.layers = &[("block_argument", None)];
            spec.special = &["call", "simple_symbol"];
        }
        Swift => {
            spec.ids = &["simple_identifier"];
            spec.layers = &[("value_argument", Some("value"))];
            spec.special = &["selector_expression"];
        }
        Scala => spec.unwrap = &[("postfix_expression", None)],
        Dart => spec.layers = &[("argument", None)],
        Lua | Luau => spec.layers = &[("expression_list", None)],
        Pascal => {
            spec.unwrap = &[("exprUnary", Some("operand"))];
            spec.address_only = true;
        }
        _ => return None,
    }
    Some(spec)
}
