// codechi:test zit
//! Tests for `side_effect_free`.

use super::expression_form::ExpressionForm;
use super::find_call::find_call;
use super::python_expression_form::python_expression_form;
use super::rust_expression_form::rust_expression_form;
use super::side_effect_free::side_effect_free;
use super::CallPosition;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language::{self, Python, Rust};

#[test]
fn side_effect_free_judges_the_whole_expression() {
    // Each content calls `f` at line 1, columns [0, 1), with the one argument under test.
    let rows: [(&str, Language, &str, bool); 7] = [
        ("operator over names", Rust, "f(x + y.z[0]);", true),
        ("call deep inside", Rust, "f(x + y.z[g()]);", false),
        ("cast judged by value", Rust, "f(x as Vec<u8>);", true),
        ("comment skipped", Rust, "f(x + /* c */ y);", true),
        ("keyword by value", Python, "f(a=x.y)", true),
        ("interpolated call", Python, "f(f'{x:{g()}}')", false),
        ("slice of names", Python, "f(x[a:b])", true),
    ];
    for (name, language, content, expected) in rows {
        let (call_kind, form): (&str, fn(&str) -> ExpressionForm) = match language {
            Rust => ("call_expression", rust_expression_form),
            _ => ("call", python_expression_form),
        };
        let tree = xiu_tree(content, language).expect("tree");
        let call = find_call(&tree, content, call_kind, CallPosition { line: 1, col: 0, end_col: 1 }).expect("call");
        let arguments = call.child_by_field_name("arguments").expect("arguments");
        let argument = arguments.named_child(0).expect("argument");
        assert_eq!(side_effect_free(argument, form), expected, "{name}");
    }
}
