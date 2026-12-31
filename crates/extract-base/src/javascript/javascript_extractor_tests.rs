// codechi:test zit
// Fork 4fdda779 languages/javascript.ts:5-103: one configuration serves JavaScript and JSX.
use super::JavaScriptExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn reports_the_language_it_was_made_for() {
    for language in [Language::Javascript, Language::Jsx] {
        assert_eq!(JavaScriptExtractor { language }.language(), language);
    }
}
