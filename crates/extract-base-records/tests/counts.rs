use extract_base_records::{parsed_by_language, yields_symbols};
use shared_model::Language;
#[test]
fn counts_parsed_symbol_files_in_input_order_including_zeroes() {
    use Language::*;
    for &language in Language::ALL {
        assert_eq!(
            yields_symbols(language),
            !matches!(language, Yaml | Twig | Properties | Xml | Unknown)
        );
    }
    assert_eq!(
        parsed_by_language(vec![(Rust, 3, 1), (Xml, 2, 1), (Python, 4, 0), (C, 2, 2)]),
        vec![("rust".into(), 1), ("python".into(), 0), ("c".into(), 2)]
    );
}

#[test]
fn kernel_and_fallback_routes_cover_the_registered_languages_once() {
    use extract_base_records::{KERNEL_LANGUAGES, TS_SIDE_LANGUAGES};
    let names = KERNEL_LANGUAGES.map(|language| language.as_str());
    assert_eq!(names.as_slice(), kernel::langs::LANGUAGES);
    for name in names {
        assert!(kernel::langs::grammar_for(name).is_some(), "{name}");
    }
    let fallback: Vec<_> = Language::ALL
        .iter()
        .copied()
        .filter(|language| *language != Language::Unknown && !KERNEL_LANGUAGES.contains(language))
        .collect();
    assert_eq!(fallback, TS_SIDE_LANGUAGES);
    assert!(!KERNEL_LANGUAGES.contains(&Language::Unknown));
}
