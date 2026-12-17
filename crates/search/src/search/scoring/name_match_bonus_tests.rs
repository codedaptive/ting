// codechi:test zut
//! `name_match_bonus`: the fork's `nameMatchBonus` arms (query-utils.ts:438-477), and the bound
//! `__tests__/deprioritize-config.test.ts` pins on them.

use crate::search::scoring::name_match_bonus;

#[test]
fn whole_query_exact_match_is_80() {
    assert_eq!(name_match_bonus("CacheBuilder", "CacheBuilder"), 80);
    assert_eq!(name_match_bonus("cachebuilder", "Cache  Builder"), 80);
    assert_eq!(name_match_bonus("child", "child"), 80);
}

#[test]
fn exact_match_on_one_of_several_tokens_is_60() {
    assert_eq!(name_match_bonus("build", "CacheBuilder build"), 60);
    // One token of 2+ characters only: not this arm (the name starts with the query instead, round(10 + 30/5)).
    assert_eq!(name_match_bonus("build", "b"), 16);
}

#[test]
fn prefix_scales_with_the_length_ratio() {
    // round(10 + 30 * 3/22) = round(14.09)
    assert_eq!(name_match_bonus("PodGCControllerOptions", "Pod"), 14);
    // round(10 + 30 * 5/8) = round(28.75): below the 40 a damped exact match must clear.
    assert_eq!(name_match_bonus("children", "child"), 29);
    assert!(name_match_bonus("children", "child") < 40);
    // round(10 + 30 * 1/4) = round(17.5) rounds half up.
    assert_eq!(name_match_bonus("abcd", "a"), 18);
}

#[test]
fn all_split_terms_in_the_name_is_15() {
    assert_eq!(name_match_bonus("getUserName", "user get"), 15);
    assert_eq!(name_match_bonus("builderCacheX", "CacheBuilder"), 15);
    assert_eq!(name_match_bonus("load_user_cfg", "user.load"), 15);
}

#[test]
fn name_containing_the_query_is_10_else_0() {
    assert_eq!(name_match_bonus("myAuthService", "auth"), 10);
    assert_eq!(name_match_bonus("foo", "bar"), 0);
    // A one-letter term is dropped, so `x` alone cannot make the all-terms arm fire.
    assert_eq!(name_match_bonus("userId", "user x"), 0);
}
