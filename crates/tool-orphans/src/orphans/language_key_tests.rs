// codechi:test zut
use crate::orphans::language_key;

#[test]
fn javascript_family_shares_one_key_but_other_languages_remain_distinct() {
    for language in ["typescript", "javascript", "tsx", "jsx", "vue", "svelte", "astro"] {
        assert_eq!(language_key(language), "js", "{language}");
    }
    assert_eq!(language_key("rust"), "rust");
    assert_eq!(language_key("swift"), "swift");
    assert_eq!(language_key("python"), "python");
}
