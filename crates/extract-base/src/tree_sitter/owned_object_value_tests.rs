// codechi:test rit
use super::{
    callable_test_support::CallableFixture,
    extract_tree_sitter,
    test_support::{named, refs},
};
use ::shared::ExtractionResult;
use ::shared::Language;

fn api(path: &str) -> ExtractionResult {
    extract_tree_sitter(
        path,
        "const api = { go() { target(); } };",
        &CallableFixture {
            language: Language::Javascript,
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    )
}

#[test]
fn an_ordinary_script_owns_the_function_members_of_its_object() {
    let result = api("src/api.js");
    assert_eq!(named(&result, "go").qualified_name, "api::go");
    assert_eq!(refs(&result, &named(&result, "go").id), ["target"]);
}

#[test]
fn a_script_named_as_minified_leaves_its_members_under_the_declaration() {
    let result = api("src/api.min.js");
    assert!(!result.nodes.iter().any(|n| n.name == "go"));
    assert_eq!(refs(&result, &named(&result, "api").id), ["target"]);
}
