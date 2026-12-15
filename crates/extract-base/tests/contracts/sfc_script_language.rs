use extract_base::components::sfc_script_language;
use ::shared_model::Language;

#[test]
fn ts_and_typescript_are_typescript_for_every_host() {
    for host in [Language::Vue, Language::Svelte] {
        assert_eq!(sfc_script_language(br#" lang="ts""#, host), Language::Typescript);
        assert_eq!(sfc_script_language(b" setup lang = 'typescript'", host), Language::Typescript);
    }
}

#[test]
fn tsx_is_tsx_in_vue_only_and_the_rest_is_javascript() {
    assert_eq!(sfc_script_language(br#" lang="tsx""#, Language::Vue), Language::Tsx);
    assert_eq!(sfc_script_language(br#" lang="tsx""#, Language::Svelte), Language::Javascript);
    assert_eq!(sfc_script_language(br#" lang="jsx""#, Language::Vue), Language::Javascript);
    assert_eq!(sfc_script_language(b"", Language::Vue), Language::Javascript);
}
