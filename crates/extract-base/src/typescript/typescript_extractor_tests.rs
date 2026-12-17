// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:185-307: one configuration serves TypeScript and TSX.
use super::TypeScriptExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn reports_the_language_it_was_made_for() {
    for language in [Language::Typescript, Language::Tsx] {
        assert_eq!(TypeScriptExtractor { language }.language(), language);
    }
}
