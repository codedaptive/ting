// codechi:test zit
use super::{
    callable_test_support::CallableFixture,
    dependencies::test_support::{find, with_tree},
    extract_tree_sitter, is_owned_object_kind, owned_object,
    test_support::{named, refs},
};
use ::shared::Language;

fn variables(language: Language) -> CallableFixture {
    CallableFixture {
        language,
        variables: &["lexical_declaration"],
        ..Default::default()
    }
}

#[test]
fn ownership_requires_a_function_member_and_the_pinned_language_gate() {
    with_tree(
        "typescript",
        "const api = { go() {} }; const data = { n: 1 };",
        |root| {
            let object = find(root, "object");
            assert!(owned_object(object, Language::Typescript).is_some());
            assert!(owned_object(object, Language::Erlang).is_none());
        },
    );
    with_tree("typescript", "const data = { n: 1 };", |root| {
        assert!(owned_object(find(root, "object"), Language::Typescript).is_none());
    });
}

#[test]
fn a_generated_file_does_not_own_its_object_members() {
    let result = extract_tree_sitter(
        "src/api.generated.ts",
        "const api = { go() { target(); } };",
        &variables(Language::Typescript),
    );
    assert!(!result.nodes.iter().any(|n| n.name == "go"));
    assert_eq!(refs(&result, &named(&result, "api").id), ["target"]);
}

#[test]
fn a_generated_file_does_not_own_the_members_of_a_local_object() {
    let result = extract_tree_sitter(
        "src/api.generated.ts",
        "function outer() { const api = { go() { target(); } }; }",
        &CallableFixture::default(),
    );
    assert!(!result.nodes.iter().any(|n| n.name == "go"));
    assert_eq!(refs(&result, &named(&result, "outer").id), ["target"]);
}

#[test]
fn minified_content_does_not_own_its_object_members() {
    let source = format!(
        "const api = {{ go() {{ target(); }} }};\nvar blob = [{}0];",
        "0,".repeat(2100)
    );
    let result = extract_tree_sitter("src/bundle.js", &source, &variables(Language::Javascript));
    assert!(!result.nodes.iter().any(|n| n.name == "go"));
    assert_eq!(refs(&result, &named(&result, "api").id), ["target"]);
}

#[test]
fn a_long_literal_line_in_an_ordinary_script_keeps_its_owned_members() {
    let source = format!(
        "const api = {{ go() {{ target(); }} }};\nconst blob = \"{}\";",
        "A".repeat(4200)
    );
    let result = extract_tree_sitter("src/blob.js", &source, &variables(Language::Javascript));
    assert_eq!(refs(&result, &named(&result, "go").id), ["target"]);
}

#[test]
fn only_object_and_object_expression_kinds_can_own_members() {
    assert!(is_owned_object_kind("object"));
    assert!(is_owned_object_kind("object_expression"));
    assert!(!is_owned_object_kind("object_literal"));
}
