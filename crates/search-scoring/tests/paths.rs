//! `score_path_relevance`: the pure parts of the fork's `__tests__/context-ranking.test.ts` (per-word scoring,
//! project-name tokens, #720), `__tests__/deprioritize-config.test.ts` (the two asymmetries, #982).

use std::collections::HashSet;

use search_scoring::score_path_relevance;

fn proj(tokens: &[&str]) -> HashSet<String> {
    tokens.iter().map(|t| t.to_string()).collect()
}

#[test]
fn counts_a_single_pascal_case_word_once_per_path_level() {
    assert_eq!(
        score_path_relevance("SuperBizAgentFrontend/app.js", "SuperBizAgent", None, false),
        5
    );
}

#[test]
fn still_splits_a_word_to_match_across_naming_conventions() {
    assert!(score_path_relevance("get_user_name.go", "getUserName", None, false) >= 10);
}

#[test]
fn credits_distinct_words_matching_different_segments() {
    let path = "src/auth/login_handler.go";
    assert!(
        score_path_relevance(path, "auth handler", None, false)
            > score_path_relevance(path, "auth", None, false)
    );
}

#[test]
fn drops_a_project_name_word_when_other_words_remain() {
    let p = proj(&["superbizagent"]);
    let path = "SuperBizAgentFrontend/app.js";
    let with_drop = score_path_relevance(path, "SuperBizAgent backend", Some(&p), false);
    let no_drop = score_path_relevance(path, "SuperBizAgent backend", None, false);
    assert!(with_drop < no_drop);
    assert_eq!(with_drop, 0);
    // The only word: kept, so a bare project-name query still scores.
    assert_eq!(
        score_path_relevance(path, "SuperBizAgent", Some(&p), false),
        5
    );
    let path = "internal/controller/chat/chat.go";
    assert_eq!(
        score_path_relevance(path, "controller chat", Some(&p), false),
        score_path_relevance(path, "controller chat", None, false)
    );
}

#[test]
fn docks_a_path_both_test_like_and_deprioritized_once() {
    let both = "example/a/foo.ts";
    assert_eq!(
        score_path_relevance(both, "foo", None, true),
        score_path_relevance(both, "foo", None, false)
    );
}

#[test]
fn does_not_waive_the_user_penalty_for_a_test_query() {
    let built_in = score_path_relevance("example/a/foo.ts", "foo test", None, false);
    let user_declared = score_path_relevance("optional-skills/a/foo.ts", "foo test", None, true);
    assert_eq!(user_declared, built_in - 15);
}

#[test]
fn scores_by_basename_directory_and_path_with_word_counts() {
    // `order` twice: +10 (basename) twice and +5 (directory) twice.
    assert_eq!(
        score_path_relevance("src/orders/order.ts", "order order", None, false),
        30
    );
    assert_eq!(score_path_relevance("a", "", None, false), 0);
    assert_eq!(score_path_relevance("a", "   ", None, true), 0);
    // Words with no terms score nothing but still make the query non-empty, so the penalty applies.
    assert_eq!(
        score_path_relevance("src/foo.test.ts", "of", None, false),
        -15
    );
}
