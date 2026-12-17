// codechi:test rit
use super::declares_extension::declares_extension;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

fn opens_with_extension(text: &str) -> bool {
    let n = node(
        "n",
        NodeKind::Class,
        "A",
        "A",
        "A.swift",
        Language::Swift,
        1,
    );
    declares_extension(&lines(text), &n)
}

#[test]
fn the_first_declaration_keyword_decides() {
    assert!(opens_with_extension("extension A {\n}"));
    assert!(opens_with_extension(
        "@MainActor\npublic extension A: P {\n}"
    ));
    assert!(!opens_with_extension("final class A {\n}"));
    assert!(!opens_with_extension(
        "@available(*, message: \"extension\") class A {\n}"
    ));
}
