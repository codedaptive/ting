//! The case-insensitive languages: the fork's `CASE_INSENSITIVE_LANGUAGES` and no others.

use resolve_base_model::types::is_case_insensitive_language;
use ::shared_model::Language::{self, *};

#[test]
fn zut_case_insensitive_languages_are_the_forks_set() {
    // Every language is checked, so a new variant is held to the set too; 42 is the count `Language` declares
    // today, and a new one must be judged against the fork's list before this number moves.
    assert_eq!(Language::ALL.len(), 42, "Language variant count");
    let case_insensitive = [Php, Pascal, Cfml, Cfscript, Cfquery, Cobol, Vbnet];
    for &language in Language::ALL {
        assert_eq!(is_case_insensitive_language(language), case_insensitive.contains(&language), "{language:?}");
    }
}
