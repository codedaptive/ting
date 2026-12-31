// codechi:test zut
use std::collections::BTreeSet;

use super::config_languages::config_languages;
use ::shared::Language;

fn paths(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn each_configuration_file_names_the_languages_it_governs_once() {
    let cases: [(&[&str], &[Language]); 4] = [
        (&[], &[]),
        (&["go.mod"], &[Language::Go]),
        (&["crates/a/Cargo.toml", "Cargo.toml"], &[Language::Rust]),
        (&["go.mod", "crates/a/Cargo.toml", "build/compile_commands.json"],
            &[Language::Go, Language::Rust, Language::C, Language::Cpp]),
    ];
    for (files, expected) in cases {
        let expected: BTreeSet<Language> = expected.iter().copied().collect();
        assert_eq!(config_languages(&paths(files)), expected, "{files:?}");
    }
}
