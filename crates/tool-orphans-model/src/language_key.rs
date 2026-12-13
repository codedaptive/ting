//! `language_key`: the same-language rule's key for a language (fork orphans.ts `languageKey`).

/// The JS family: its files call each other all the time (`.ts` calling a `.tsx` export, a `.vue` script calling a
/// `.ts` one), so it is one language for the same-language rule.
const JS_FAMILY: [&str; 7] = ["typescript", "javascript", "tsx", "jsx", "vue", "svelte", "astro"];

/// `"js"` for a language of the JS family, else the language itself.
pub fn language_key(language: &str) -> &str {
    if JS_FAMILY.contains(&language) {
        "js"
    } else {
        language
    }
}
