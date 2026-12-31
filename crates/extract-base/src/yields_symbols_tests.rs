// codechi:test zut
//! `NO_SYMBOLS` transcribes the fork's `yieldsSymbols` and `isFileLevelOnlyLanguage` (`src/extraction/grammars.ts`)
//! over its `LANGUAGES` (`src/types.ts`), which `Language::ALL` mirrors. The test reads neither fork file, so a
//! change to either needs this list updated by hand.

use super::yields_symbols;
use ::shared::Language;

const NO_SYMBOLS: [Language; 5] = [
    Language::Yaml,
    Language::Twig,
    Language::Properties,
    Language::Xml,
    Language::Unknown,
];

#[test]
fn zut_file_level_xml_and_unknown_do_not_yield_symbols() {
    for language in NO_SYMBOLS {
        assert!(!yields_symbols(language), "{language:?} should not yield symbols");
    }
}

#[test]
fn zut_all_other_languages_yield_symbols() {
    let mut true_count = 0;
    for &language in Language::ALL {
        if NO_SYMBOLS.contains(&language) {
            continue;
        }
        assert!(yields_symbols(language), "{language:?} should yield symbols");
        true_count += 1;
    }
    assert_eq!(true_count, 37);
    assert_eq!(NO_SYMBOLS.len() + true_count, Language::ALL.len());
}
