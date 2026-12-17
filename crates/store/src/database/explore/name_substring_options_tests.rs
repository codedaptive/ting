// codechi:test zit
//! Default options are the fork's unconstrained, 30-row, prefix-inclusive scan.
use super::NameSubstringOptions;
#[test]
fn substring_options_default_contract() {
    let options = NameSubstringOptions::default();
    assert!(options.kinds.is_empty());
    assert!(options.languages.is_empty());
    assert_eq!(options.limit, 30);
    assert!(!options.exclude_prefix);
}
