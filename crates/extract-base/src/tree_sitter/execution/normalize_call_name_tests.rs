// codechi:test zut
//! Sibling tests for `normalize_call_name` (f2b04c92 tree-sitter.ts:6470-6495).

use super::normalize_call_name;
use ::shared::Language;

fn normalized(name: &str, language: Language) -> String {
    normalize_call_name(name.to_string(), language)
}

// tree-sitter.ts:6476-6477: a Go conversion `(*T)(x)` names the inner type, the `*` dropped.
#[test]
fn a_parenthesized_pointer_conversion_names_the_inner_type() {
    assert_eq!(normalized("(*T)", Language::Go), "T");
    assert_eq!(normalized("( * pkg.T )", Language::Go), "pkg.T");
}

// tree-sitter.ts:6476-6477: any parenthesized callee names its inner dotted name, in any language.
#[test]
fn a_parenthesized_name_names_its_inner_name() {
    assert_eq!(normalized("(handler)", Language::C), "handler");
    assert_eq!(normalized("(a.b)", Language::Typescript), "a.b");
}

// tree-sitter.ts:6476: an inner expression that is no dotted name, or a second `*`, is left as written.
#[test]
fn a_parenthesized_expression_that_is_no_name_is_kept() {
    assert_eq!(normalized("(a + b)", Language::Go), "(a + b)");
    assert_eq!(normalized("(**T)", Language::Go), "(**T)");
    assert_eq!(normalized("()", Language::C), "()");
}

// tree-sitter.ts:6488-6495: a C/C++ template callee drops its template arguments, qualified or not.
#[test]
fn a_c_family_template_callee_drops_its_arguments() {
    assert_eq!(normalized("fn<T, 256>", Language::Cpp), "fn");
    assert_eq!(normalized("ns::fn<T>", Language::Cpp), "ns::fn");
    assert_eq!(normalized("kernel<float>", Language::C), "kernel");
}

// tree-sitter.ts:6491: an `operator<` callee keeps its `<`, which is the operator itself.
#[test]
fn an_operator_callee_keeps_its_angle_bracket() {
    assert_eq!(normalized("operator<", Language::Cpp), "operator<");
    assert_eq!(normalized("a.operator<<", Language::Cpp), "a.operator<<");
}

// tree-sitter.ts:6490: only C and C++ strip template arguments; a Java or TS name keeps them.
#[test]
fn other_languages_keep_angle_brackets() {
    assert_eq!(normalized("fn<T>", Language::Java), "fn<T>");
    assert_eq!(normalized("make<T>", Language::Typescript), "make<T>");
}

// tree-sitter.ts:6470-6495: a plain name is unchanged.
#[test]
fn a_plain_name_is_unchanged() {
    assert_eq!(normalized("pkg.Func", Language::Go), "pkg.Func");
    assert_eq!(normalized("", Language::Cpp), "");
}
