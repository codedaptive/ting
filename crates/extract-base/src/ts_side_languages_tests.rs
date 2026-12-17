// codechi:test zit
use super::{KERNEL_LANGUAGES, TS_SIDE_LANGUAGES};
use ::shared::Language;

#[test]
fn with_the_kernel_list_it_covers_every_known_language_once() {
    for language in Language::ALL.iter().copied().filter(|l| *l != Language::Unknown) {
        let in_kernel = KERNEL_LANGUAGES.contains(&language);
        let ts_side = TS_SIDE_LANGUAGES.contains(&language);
        assert!(in_kernel != ts_side, "{language}: kernel {in_kernel}, ts-side {ts_side}");
    }
}

#[test]
fn unknown_is_in_neither_list() {
    assert!(!TS_SIDE_LANGUAGES.contains(&Language::Unknown));
    assert!(!KERNEL_LANGUAGES.contains(&Language::Unknown));
}

#[test]
fn keeps_language_declaration_order() {
    let positions: Vec<usize> =
        TS_SIDE_LANGUAGES.iter().map(|l| Language::ALL.iter().position(|a| a == l).unwrap()).collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn names_the_languages_the_request_lists() {
    for language in [Language::Svelte, Language::Vue, Language::Razor, Language::Liquid, Language::Pascal, Language::Cobol] {
        assert!(TS_SIDE_LANGUAGES.contains(&language), "{language}");
    }
}
