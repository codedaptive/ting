// codechi:test zut
use ::shared::Language;

use super::is_jsx_family::is_jsx_family;

#[test]
fn typescript_files_cannot_write_jsx() {
    // 4fdda779 callback-synthesizer.ts:65-66: `JSX_FAMILY = ['tsx', 'jsx', 'javascript']`.
    for language in [Language::Tsx, Language::Jsx, Language::Javascript] {
        assert!(is_jsx_family(language), "{language}");
    }
    for language in [Language::Typescript, Language::Vue] {
        assert!(!is_jsx_family(language), "{language}");
    }
}
