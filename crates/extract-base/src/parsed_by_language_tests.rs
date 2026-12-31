// codechi:test zut
use ::shared::Language;

use super::parsed_by_language::parsed_by_language;

macro_rules! parsed_by_language_cases {
    ($($name:ident: $counts:expr => $expected:expr;)+) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(parsed_by_language($counts), $expected);
            }
        )+
    };
}

parsed_by_language_cases! {
    zut_parsed_by_language_drops_every_non_yielding_language:
        vec![
            (Language::Yaml, 4, 2),
            (Language::Twig, 3, 1),
            (Language::Properties, 2, 1),
            (Language::Xml, 1, 1),
            (Language::Unknown, 5, 0),
        ] => Vec::<(String, usize)>::new();
    zut_parsed_by_language_keeps_yielding_languages_in_input_order:
        vec![
            (Language::Rust, 3, 1),
            (Language::Xml, 2, 1),
            (Language::Python, 4, 0),
            (Language::C, 2, 2),
        ] => vec![("rust".into(), 1), ("python".into(), 0), ("c".into(), 2)];
}
