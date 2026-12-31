// codechi:test zit
use super::rank_fixture::{catalog, catalog_with_vocab, node};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn zut_segment_vocab_a_name_must_carry_two_of_the_query_words() {
    // Fork index.ts:2711-2730.
    let cat = catalog(&[node("1", "ParseConfig", "a.rs"), node("2", "LoadConfig", "a.rs"), node("3", "RenderView", "a.rs")]);
    assert_eq!(cat.segment_seed_names(&words(&["parse", "config"])), vec!["ParseConfig"]);
}

#[test]
fn zut_segment_vocab_equal_coverage_is_ordered_by_length_then_name() {
    // Fork queries.ts:1192 and index.ts:2762.
    let cat = catalog(&[node("1", "ParseConfig", "a.rs"), node("2", "ConfigParse", "a.rs"), node("3", "ParseOrConfig", "a.rs")]);
    assert_eq!(cat.segment_seed_names(&words(&["parse", "config"])), vec!["ConfigParse", "ParseConfig", "ParseOrConfig"]);
}

#[test]
fn zut_segment_vocab_a_single_rare_word_seeds_names_shortest_first() {
    // Fork queries.ts:1232 and index.ts:2734-2762.
    let cat = catalog(&[node("1", "WidgetRenderer", "a.rs"), node("2", "WidgetFactory", "a.rs")]);
    assert_eq!(cat.segment_seed_names(&words(&["widget"])), vec!["WidgetFactory", "WidgetRenderer"]);
}

#[test]
fn zut_segment_vocab_a_rare_word_held_by_one_name_seeds_nothing() {
    // Fork queries.ts:1210 and index.ts:2734.
    let cat = catalog(&[node("1", "GadgetBox", "a.rs")]);
    assert!(cat.segment_seed_names(&words(&["gadget"])).is_empty());
}

#[test]
fn zut_segment_vocab_a_rare_word_skips_single_segment_names() {
    // Fork index.ts:2746.
    let cat = catalog(&[node("1", "Widget", "a.rs"), node("2", "WidgetCache", "a.rs")]);
    assert_eq!(cat.segment_seed_names(&words(&["widget"])), vec!["WidgetCache"]);
}

#[test]
fn zut_segment_vocab_stale_cooccurrence_suppresses_rare_fallback() {
    // Fork index.ts:2711-2730.
    let cat = catalog_with_vocab(&[node("1", "WidgetFactory", "a.rs"), node("2", "WidgetCache", "a.rs")], &[
        ("parse", "ParseConfigOld"), ("config", "ParseConfigOld"), ("widget", "WidgetFactory"), ("widget", "WidgetCache")]);
    assert_eq!(cat.segment_seed_names(&words(&["parse", "config", "widget"])), vec!["ParseConfigOld"]);
}

#[test]
fn zut_segment_vocab_stale_name_counts_toward_rarity() {
    // Fork queries.ts:1210 and index.ts:2734.
    let cat = catalog_with_vocab(&[node("1", "WidgetFactory", "a.rs")], &[("widget", "WidgetFactory"), ("widget", "WidgetGone")]);
    assert_eq!(cat.segment_seed_names(&words(&["widget"])), vec!["WidgetGone", "WidgetFactory"]);
}

const NAMES: [&str; 26] = [
    "WidgetAa", "WidgetAb", "WidgetAc", "WidgetAd", "WidgetAe", "WidgetAf", "WidgetAg", "WidgetAh", "WidgetAi", "WidgetAj", "WidgetAk", "WidgetAl", "WidgetAm", "WidgetAn", "WidgetAo", "WidgetAp", "WidgetAq", "WidgetAr", "WidgetAs", "WidgetAt", "WidgetAu", "WidgetAv", "WidgetAw", "WidgetAx", "WidgetAy", "WidgetAz",
];

#[test]
fn zut_segment_vocab_rarity_ceiling_accepts_25_and_rejects_26() {
    // Fork queries.ts:1210 and index.ts:2734,2787.
    let pairs: Vec<_> = NAMES.iter().map(|name| ("widget", *name)).collect();
    let at = catalog_with_vocab(&[], &pairs[..25]);
    let over = catalog_with_vocab(&[], &pairs);
    assert_eq!(at.segment_seed_names(&words(&["widget"])), vec!["WidgetAa", "WidgetAb", "WidgetAc", "WidgetAd", "WidgetAe", "WidgetAf", "WidgetAg", "WidgetAh", "WidgetAi", "WidgetAj", "WidgetAk", "WidgetAl"]);
    assert!(over.segment_seed_names(&words(&["widget"])).is_empty());
}

#[test]
fn zut_segment_vocab_tier_a_cuts_to_24() {
    // Fork queries.ts:1192-1193.
    let pairs: Vec<_> = NAMES.iter().flat_map(|name| [("widget", *name), ("config", *name)]).collect();
    let cat = catalog_with_vocab(&[], &pairs);
    assert_eq!(cat.segment_seed_names(&words(&["widget", "config"])), vec!["WidgetAa", "WidgetAb", "WidgetAc", "WidgetAd", "WidgetAe", "WidgetAf", "WidgetAg", "WidgetAh", "WidgetAi", "WidgetAj", "WidgetAk", "WidgetAl", "WidgetAm", "WidgetAn", "WidgetAo", "WidgetAp", "WidgetAq", "WidgetAr", "WidgetAs", "WidgetAt", "WidgetAu", "WidgetAv", "WidgetAw", "WidgetAx"]);
}

#[test]
fn zut_segment_vocab_tier_b_takes_12_shortest_per_segment() {
    // Fork queries.ts:1232.
    let cat = catalog_with_vocab(&[], &[("widget", "WidgetLongerName"), ("widget", "WidgetAa"), ("widget", "WidgetAb"), ("widget", "WidgetAc"), ("widget", "WidgetAd"), ("widget", "WidgetAe"), ("widget", "WidgetAf"), ("widget", "WidgetAg"), ("widget", "WidgetAh"), ("widget", "WidgetAi"), ("widget", "WidgetAj"), ("widget", "WidgetAk"), ("widget", "WidgetAl")]);
    assert_eq!(cat.segment_seed_names(&words(&["widget"])), vec!["WidgetAa", "WidgetAb", "WidgetAc", "WidgetAd", "WidgetAe", "WidgetAf", "WidgetAg", "WidgetAh", "WidgetAi", "WidgetAj", "WidgetAk", "WidgetAl"]);
}

#[test]
fn zut_segment_vocab_empty_vocab_does_not_derive_seeds_from_nodes() {
    // Fork queries.ts:1174,1210.
    let cat = catalog_with_vocab(&[node("1", "ParseConfig", "a.rs")], &[]);
    assert!(cat.segment_seed_names(&words(&["parse", "config"])).is_empty());
}
