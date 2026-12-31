// codechi:test rit
//! `score_path_relevance`: the pure parts of the fork's `__tests__/context-ranking.test.ts` (per-word scoring,
//! project-name tokens, #720), `__tests__/deprioritize-config.test.ts` (the two asymmetries, #982) and
//! `__tests__/explore-long-query.test.ts` (a query prepared once scores every path as re-splitting it would, #2620).

use std::collections::HashSet;

use ::shared::is_test_file;
use crate::search::scoring::extract_search_terms;
use crate::search::scoring::normalize_name_token;
use crate::search::scoring::score_path_relevance;
use crate::search::scoring::PathRelevanceQuery;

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

/// The fork's reference: the query re-split for every path (explore-long-query.test.ts).
fn reference(file_path: &str, query: &str, tokens: Option<&HashSet<String>>, dep: bool) -> i32 {
    let path_lower = file_path.to_lowercase();
    let (dir, file) = match file_path.rfind('/') {
        Some(i) => (&file_path[..i], &file_path[i + 1..]),
        None => (".", file_path),
    };
    let (file_name, dir_name) = (file.to_lowercase(), dir.to_lowercase());
    let all: Vec<&str> = query.split_whitespace().collect();
    if all.is_empty() {
        return 0;
    }
    let kept: Vec<&str> = match tokens {
        Some(t) if !t.is_empty() => all
            .iter()
            .copied()
            .filter(|w| !t.contains(&normalize_name_token(w)))
            .collect(),
        _ => all.clone(),
    };
    let scored = if kept.is_empty() { all } else { kept };
    let mut score = 0;
    for word in scored {
        let sub = extract_search_terms(word, false);
        if sub.is_empty() {
            continue;
        }
        if sub.iter().any(|t| file_name.contains(t.as_str())) {
            score += 10;
        }
        if sub.iter().any(|t| dir_name.contains(t.as_str())) {
            score += 5;
        } else if sub.iter().any(|t| path_lower.contains(t.as_str())) {
            score += 3;
        }
    }
    let q = query.to_lowercase();
    let test_query = q.contains("test") || q.contains("spec");
    if (!test_query && is_test_file(file_path)) || dep {
        score -= 15;
    }
    score
}

#[test]
fn a_query_prepared_once_scores_every_path_as_re_splitting_does() {
    let long: Vec<&str> = (0..200)
        .map(|i| ["order", "service", "ledger", "Submit", "superbizagent"][i % 5])
        .collect();
    let long = long.join(" ");
    let queries = [
        "how does the order service submit an order",
        "OrderService.submit order ORDER order_service submitOrder",
        "SuperBizAgent agent routes for the agent",
        "test the order service",
        "   ",
        "",
        "spec",
        "the of and",
        long.as_str(),
    ];
    let paths = [
        "src/orders/order-service.ts",
        "src/orders/__tests__/order-service.test.ts",
        "SuperBizAgent/agent/routes.ts",
        "lib/ledger.rb",
        "packages/submit/index.js",
        "examples/order/main.go",
        "README.md",
        "a",
    ];
    let token_sets = [None, Some(proj(&[])), Some(proj(&["superbizagent"]))];
    for query in queries {
        for tokens in &token_sets {
            let prepared = PathRelevanceQuery::new(query, tokens.as_ref());
            for path in paths {
                for dep in [false, true] {
                    assert_eq!(
                        prepared.score(path, dep),
                        reference(path, query, tokens.as_ref(), dep),
                        "{query} | {path}"
                    );
                }
            }
        }
    }
}
