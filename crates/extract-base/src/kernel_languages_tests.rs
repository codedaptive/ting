// codechi:test zut
use super::KERNEL_LANGUAGES;

#[test]
fn matches_the_kernels_own_language_list_in_order() {
    let ours: Vec<&str> = KERNEL_LANGUAGES.iter().map(|l| l.as_str()).collect();
    assert_eq!(ours, ::kernel::langs::LANGUAGES.to_vec());
}

#[test]
fn the_kernel_has_a_grammar_for_each() {
    for language in KERNEL_LANGUAGES {
        assert!(::kernel::langs::grammar_for(language.as_str()).is_some(), "{language}");
    }
}
