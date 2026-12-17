// codechi:test zit
//! `Default` for `SearchOptions`: the fork's defaults.

use super::search_options::SearchOptions;

#[test]
fn is_the_forks_limit_100_offset_0_with_nothing_filtered_or_deprioritized() {
    let options = SearchOptions::default();
    assert_eq!((options.limit, options.offset), (100, 0));
    assert!(options.kinds.is_empty() && options.languages.is_empty());
    assert!(!options.unknown_kind);
    assert!(options.project_name_tokens.is_none() && options.deprioritized.is_none());
}
