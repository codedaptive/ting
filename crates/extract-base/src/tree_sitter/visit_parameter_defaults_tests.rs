// codechi:test zit
use super::{
    callable_test_support::CallableFixture,
    extract_tree_sitter,
    test_support::{named, refs},
};
use ::shared::Language;

#[test]
fn nested_patterns_visit_only_defaults_and_computed_keys_in_source_order() {
    let source = "function run([x = first(), ...rest] = list(), { item = make(), [key()]: other = last() } = object()) { done(); }";
    let result = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    assert_eq!(
        refs(&result, &named(&result, "run").id),
        ["first", "list", "make", "key", "last", "object", "done"]
    );
    assert_eq!(result.unresolved_references.len(), 7);
}

#[test]
fn defaults_use_the_pinned_parameters_field_and_only_the_four_ts_js_languages() {
    for language in [
        Language::Typescript,
        Language::Tsx,
        Language::Javascript,
        Language::Jsx,
        Language::Arkts,
        Language::Python,
        Language::Erlang,
    ] {
        let result = extract_tree_sitter(
            "test.ts",
            "function run(x = pick()) { done(); }",
            &CallableFixture {
                language,
                params: "missing",
                ..Default::default()
            },
        );
        let expected = match language {
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx => {
                vec!["pick", "done"]
            }
            _ => vec!["done"],
        };
        assert_eq!(
            refs(&result, &named(&result, "run").id),
            expected,
            "{language:?}"
        );
    }
}

#[test]
fn anonymous_unbound_functions_keep_defaults_and_body_calls_on_the_file() {
    let result = extract_tree_sitter(
        "test.ts",
        "consume((x = first()) => { done(); });",
        &CallableFixture::default(),
    );
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(refs(&result, "file:test.ts"), ["consume", "first", "done"]);
}
