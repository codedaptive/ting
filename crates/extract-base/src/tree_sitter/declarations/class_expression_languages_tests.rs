// codechi:test zut
//! `CLASS_EXPRESSION_LANGUAGES`: the languages whose `class` node is a class expression (f2b04c92 tree-sitter.ts:467).

use super::CLASS_EXPRESSION_LANGUAGES;
use ::shared::Language;

// tree-sitter.ts:467: the TS/JS family and ArkTS, and nothing else.
#[test]
fn the_ts_js_family_and_arkts_are_class_expression_languages() {
    let expected = [Language::Typescript, Language::Tsx, Language::Javascript, Language::Jsx, Language::Arkts];
    assert!(expected.iter().all(|l| CLASS_EXPRESSION_LANGUAGES.contains(l)));
    assert_eq!(CLASS_EXPRESSION_LANGUAGES.len(), expected.len());
}

// tree-sitter.ts:467: a language whose grammar also has a `class` node kind is not in the set.
#[test]
fn other_languages_are_not_class_expression_languages() {
    let others = [Language::Ruby, Language::Python, Language::Java, Language::Swift, Language::Kotlin, Language::Php];
    assert!(others.iter().all(|l| !CLASS_EXPRESSION_LANGUAGES.contains(l)));
}
