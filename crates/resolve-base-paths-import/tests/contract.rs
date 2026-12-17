mod cases;
use cases::fixtures;

#[test]
fn script_and_component_languages() {
    use resolve_base_paths_import::is_esm_language;
    use shared_model::Language::*;
    for language in [Typescript, Tsx, Javascript, Jsx, Arkts, Svelte, Vue, Astro] {
        assert!(is_esm_language(language));
    }
    for language in [C, Cpp, Python, Unknown] {
        assert!(!is_esm_language(language));
    }
}
