// codechi:test zut
//! `Language`: the whole CodeGraph list, in order, with `Unknown` last, and every language the kernel extracts.

use super::Language;

#[test]
fn there_are_forty_two_and_unknown_is_last() {
    assert_eq!(Language::ALL.len(), 42);
    assert_eq!(Language::ALL.last(), Some(&Language::Unknown));
}

#[test]
fn every_language_the_kernel_extracts_is_one_of_ours() {
    for name in ::kernel::langs::LANGUAGES {
        assert!(
            name.parse::<Language>().is_ok(),
            "kernel language {name} is missing from Language"
        );
    }
}

#[test]
fn text_forms_are_unique_and_round_trip() {
    let mut seen = std::collections::HashSet::new();
    for language in Language::ALL {
        assert!(
            seen.insert(language.as_str()),
            "duplicate text {}",
            language.as_str()
        );
        assert_eq!(language.as_str().parse::<Language>(), Ok(*language));
    }
}
