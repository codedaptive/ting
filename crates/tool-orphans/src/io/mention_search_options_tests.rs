// codechi:test zut
use super::mention_search_options;

#[test]
fn zut_mention_options_set_limit_with_other_defaults() {
    let options = mention_search_options(123);
    assert_eq!(options.max_hits, 123);
    assert_eq!(options.in_prefix, None);
    assert!(!options.fixed);
    assert!(!options.ignore_case);
    assert!(!options.strict);
    assert_eq!(options.focus, None);
}
