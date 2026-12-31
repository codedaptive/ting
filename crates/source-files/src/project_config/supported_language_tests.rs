// codechi:test zut
use super::supported_language::supported_language;
use ::shared::Language;

#[test]
fn accepts_the_forty_one_current_supported_ids_including_cfquery() {
    let supported: Vec<_> = Language::ALL.iter().copied().filter(|language| *language != Language::Unknown).collect();
    assert_eq!(supported.len(), 41);
    for language in supported {
        assert_eq!(supported_language(language.as_str()), Some(language));
    }
    assert_eq!(supported_language("cfquery"), Some(Language::Cfquery));
}

#[test]
fn unknown_and_non_exact_ids_have_no_language() {
    for name in ["unknown", "", "TypeScript", " typescript ", "pyhton", "__proto__"] {
        assert_eq!(supported_language(name), None, "{name}");
    }
}
