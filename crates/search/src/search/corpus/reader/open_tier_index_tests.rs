// codechi:test rit
use super::open_tier_index::open_tier_index;
use super::tier_matches_tests::kit_tier;
use ::shared::test_support::TempDir;

fn list(terms: &[&str]) -> Vec<String> {
    terms.iter().map(|t| t.to_string()).collect()
}

#[test]
fn a_missing_tier_is_none_and_is_not_created() {
    let dir = TempDir::new("open-tier-missing");
    assert!(open_tier_index(&dir.join("t.db")).unwrap().is_none());
    assert!(!dir.join("t.db").exists());
}

#[test]
fn a_tier_holds_its_terms_sorted_by_bytes_and_maps_each() {
    let dir = TempDir::new("open-tier");
    let path = dir.join("t.db");
    let docs = [
        ("n1".to_string(), list(&["zeta", "alpha", "\u{e9}t\u{e9}"])),
        ("n2".to_string(), list(&["beta", "alpha", "ab"])),
    ];
    kit_tier(&path, &docs);
    let tier = open_tier_index(&path).unwrap().unwrap();
    assert_eq!(
        tier.vocabulary,
        ["ab", "alpha", "beta", "zeta", "\u{e9}t\u{e9}"]
    );
    assert_eq!(tier.terms.len(), tier.vocabulary.len());
    for term in &tier.vocabulary {
        assert!(tier.terms.contains_key(term), "{term} is not in the term map");
    }
}

#[test]
fn a_term_with_no_fts_token_is_in_the_term_map_but_not_the_vocabulary() {
    let dir = TempDir::new("open-tier-padding-term");
    let path = dir.join("t.db");
    // " " is formats 1 and 2's padding term; "-" is another term with no unicode61 token.
    let docs = [
        ("n1".to_string(), list(&["alpha", "beta"])),
        ("\u{1}pad:0".to_string(), list(&[" "])),
        ("n2".to_string(), list(&["-", "alpha"])),
    ];
    kit_tier(&path, &docs);
    let tier = open_tier_index(&path).unwrap().unwrap();
    assert_eq!(tier.vocabulary, ["alpha", "beta"]);
    assert_eq!(tier.terms.len(), 4);
    assert!(tier.terms.contains_key(" ") && tier.terms.contains_key("-"));
}
