// codechi:test rit
use super::{super::extract_tree_sitter, test_support::Config};
use ::shared::Language;
use ::shared::ReferenceKind;
#[test]
fn go_shadowed_and_unshadowed_uses_in_different_scopes_both_reach_resolution() {
    let result = extract_tree_sitter("test.go", "package p\nfunc run() {\n { callback := local; register(callback) }\n register(callback)\n}\nfunc callback() {}", &Config {
        language: Language::Go, functions: &["function_declaration"], methods: &[], classes: &[], calls: &["call_expression"], hooks: Box::new(()), options: Default::default,
    });
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::FunctionRef)
        .collect();
    assert_eq!(refs.len(), 2);
    assert_eq!(refs.iter().map(|r| r.line).collect::<Vec<_>>(), [3, 4]);
    assert!(refs.iter().all(|r| r.reference_name == "callback"));
}
