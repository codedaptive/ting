// codechi:test zut
//! `FILE_LEVEL_LANGUAGES` holds the fork's `isFileLevelOnlyLanguage` set: yaml, twig and properties, nothing else.

use super::{FILE_LEVEL_LANGUAGES, Language};

#[test]
fn holds_yaml_twig_and_properties_only() {
    let rows = [
        (Language::Yaml, true),
        (Language::Twig, true),
        (Language::Properties, true),
        (Language::Xml, false),
        (Language::Typescript, false),
    ];
    for (language, expected) in rows {
        assert_eq!(FILE_LEVEL_LANGUAGES.contains(&language), expected, "{language:?}");
    }
}
