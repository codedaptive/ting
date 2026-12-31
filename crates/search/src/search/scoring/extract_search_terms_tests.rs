// codechi:test zut
//! `extract_search_terms`: the fork's `extractSearchTerms` (query-utils.ts:156-215).

use crate::search::scoring::extract_search_terms;

#[test]
fn keeps_the_compound_and_its_camel_parts() {
    assert_eq!(
        extract_search_terms("getUserName", false),
        vec!["getusername", "get", "user", "name"]
    );
}

#[test]
fn keeps_snake_compounds_and_drops_stop_words_and_short_words() {
    assert_eq!(
        extract_search_terms("the scrape_loop of UserService", false),
        vec![
            "userservice",
            "scrape_loop",
            "scrape",
            "loop",
            "user",
            "service"
        ]
    );
}

#[test]
fn reads_word_boundaries_as_ascii() {
    // `_` is a word character, so `BarBaz` after it is no compound of its own.
    assert_eq!(
        extract_search_terms("foo_BarBaz", false),
        vec!["foo_barbaz", "foo", "bar", "baz"]
    );
    // Acronym runs split before their last capital.
    assert_eq!(
        extract_search_terms("parseHTMLDocument", false),
        vec!["parsehtmldocument", "parse", "html", "document"]
    );
}

#[test]
fn splits_dots_and_any_other_non_alphanumeric() {
    assert_eq!(
        extract_search_terms("app.config/router-main", false),
        vec!["app", "config", "router", "main"]
    );
    assert!(extract_search_terms("the of and", false).is_empty());
    assert!(extract_search_terms("", true).is_empty());
}

#[test]
fn adds_stem_variants_unless_asked_not_to() {
    assert_eq!(
        extract_search_terms("caching", true),
        vec!["caching", "cach", "cache"]
    );
    assert_eq!(extract_search_terms("caching", false), vec!["caching"]);
    // A stem already a token, or a stop word, is not added again.
    assert_eq!(
        extract_search_terms("builder build", true),
        vec!["builder", "build", "builde"]
    );
    assert_eq!(
        extract_search_terms("worked", true),
        vec!["worked", "worke"]
    );
}
