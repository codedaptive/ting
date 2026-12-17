// codechi:test rit
use super::module_config_languages;
use shared::Language;

#[test]
fn zut_languages_empty_for_no_changes() {
    assert!(module_config_languages(&[]).is_empty());
}

#[test]
fn zut_languages_match_whole_path_segments_and_deduplicate_in_insertion_order() {
    let changed = [
        "nested/compile_commands.json",
        "go.mod",
        "pkg/Cargo.toml",
        "other/go.mod",
        "Cargo.toml",
        "compile_commands.json",
    ]
    .map(String::from);
    assert_eq!(
        module_config_languages(&changed),
        [Language::C, Language::Cpp, Language::Go, Language::Rust]
    );
}

#[test]
fn zut_languages_other_names_use_esm_family_in_order() {
    let expected = [
        Language::Typescript,
        Language::Javascript,
        Language::Tsx,
        Language::Jsx,
        Language::Arkts,
        Language::Svelte,
        Language::Vue,
        Language::Astro,
    ];
    for path in [
        "tsconfig.json",
        "jsconfig.json",
        "notgo.mod",
        "x/notCargo.toml",
        "x/notcompile_commands.json",
    ] {
        assert_eq!(
            module_config_languages(&[path.to_string()]),
            expected,
            "{path}"
        );
    }
}

#[test]
fn zut_languages_append_new_families_without_repeating_esm() {
    let changed = [
        "pkg/Cargo.toml",
        "tsconfig.json",
        "go.mod",
        "jsconfig.json",
        "compile_commands.json",
    ]
    .map(String::from);
    assert_eq!(
        module_config_languages(&changed),
        [
            Language::Rust,
            Language::Typescript,
            Language::Javascript,
            Language::Tsx,
            Language::Jsx,
            Language::Arkts,
            Language::Svelte,
            Language::Vue,
            Language::Astro,
            Language::Go,
            Language::C,
            Language::Cpp
        ]
    );
}
