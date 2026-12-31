// codechi:test zut
//! `segment_lookup_variants`: the fork's `__tests__/identifier-segments.test.ts` (segmentLookupVariants).

use crate::search::segments::segment_lookup_variants;

#[test]
fn folds_trailing_s_and_es() {
    assert_eq!(
        segment_lookup_variants("services"),
        vec!["services", "service"]
    );
    assert_eq!(
        segment_lookup_variants("machines"),
        vec!["machines", "machine"]
    );
    assert_eq!(segment_lookup_variants("classes"), vec!["classes", "class"]);
    assert_eq!(segment_lookup_variants("hashes"), vec!["hashes", "hash"]);
}

#[test]
fn a_trailing_ss_is_singular() {
    assert_eq!(segment_lookup_variants("class"), vec!["class"]);
    assert_eq!(segment_lookup_variants("process"), vec!["process"]);
}

#[test]
fn ambiguous_endings_emit_both_keys() {
    assert_eq!(
        segment_lookup_variants("caches"),
        vec!["caches", "cach", "cache"]
    );
    assert_eq!(
        segment_lookup_variants("databases"),
        vec!["databases", "databas", "database"]
    );
}

#[test]
fn never_strips_a_word_below_the_minimum() {
    assert_eq!(segment_lookup_variants("bus"), vec!["bus"]);
    assert_eq!(segment_lookup_variants("boxes"), vec!["boxes"]);
    // 5 chars: the 1-strip is allowed, the 2-strip is not.
    assert_eq!(
        segment_lookup_variants("heroes"),
        vec!["heroes", "hero", "heroe"]
    );
    assert_eq!(segment_lookup_variants("goes"), vec!["goes"]);
    assert_eq!(segment_lookup_variants("shoes"), vec!["shoes", "shoe"]);
}
