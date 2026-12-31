// codechi:test zit
use super::rank_fixture::{catalog, catalog_with_vocab, node, of_kind};
use ::shared::NodeKind;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn names_come_in_segment_key_order_and_repeat_before_deduplication() {
    let cat = catalog(&[node("1", "ParseConfig", "a.rs"), node("2", "LoadConfig", "a.rs")]);
    assert_eq!(
        cat.segment_candidate_names(&words(&["parse", "config"]), 10),
        vec!["LoadConfig", "ParseConfig", "ParseConfig"]
    );
}

#[test]
fn the_limit_cuts_the_list_in_that_order() {
    let cat = catalog(&[node("1", "ParseConfig", "a.rs"), node("2", "LoadConfig", "a.rs")]);
    assert_eq!(
        cat.segment_candidate_names(&words(&["parse", "config"]), 2),
        vec!["LoadConfig", "ParseConfig"]
    );
}

#[test]
fn a_word_no_live_segment_carries_proposes_nothing() {
    let cat = catalog(&[of_kind(NodeKind::File, node("1", "ParseConfig", "a.rs"))]);
    assert!(cat.segment_candidate_names(&words(&["parse", "zzz"]), 10).is_empty());
}

#[test]
fn zut_segment_vocab_stale_candidate_does_not_consume_limit() {
    // Fork queries.ts:2297-2298.
    let cat = catalog_with_vocab(&[node("1", "ParseLive", "a.rs")], &[("parse", "ParseGone"), ("parse", "ParseLive")]);
    assert_eq!(cat.segment_candidate_names(&words(&["parse"]), 1), vec!["ParseLive"]);
}

#[test]
fn zut_segment_vocab_import_only_candidate_is_skipped() {
    // Fork queries.ts:2297.
    let cat = catalog_with_vocab(&[of_kind(NodeKind::Import, node("1", "ParseImport", "a.rs"))], &[("parse", "ParseImport")]);
    assert!(cat.segment_candidate_names(&words(&["parse"]), 1).is_empty());
}

#[test]
fn zut_segment_vocab_empty_vocab_does_not_derive_candidates_from_nodes() {
    // Fork queries.ts:2250-2300.
    let cat = catalog_with_vocab(&[node("1", "ParseConfig", "a.rs")], &[]);
    assert!(cat.segment_candidate_names(&words(&["parse"]), 10).is_empty());
}
