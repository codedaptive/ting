// codechi:test zit
//! `PathRelevanceQuery::new`.

use std::collections::HashSet;

use crate::search::scoring::PathRelevanceQuery;

fn words(q: &PathRelevanceQuery) -> Vec<(Vec<&str>, i32)> {
    q.words
        .iter()
        .map(|(sub, n)| (sub.iter().map(String::as_str).collect(), *n))
        .collect()
}

#[test]
fn groups_words_with_the_same_sub_terms_and_counts_them() {
    let q = PathRelevanceQuery::new("Order order the getUser", None);
    assert_eq!(
        words(&q),
        vec![(vec!["order"], 2), (vec!["getuser", "get", "user"], 1)]
    );
    assert!(!q.empty);
    assert!(!q.is_test_query);
}

#[test]
fn drops_project_name_words_only_when_others_remain() {
    let tokens: HashSet<String> = ["superbizagent".to_string()].into();
    let q = PathRelevanceQuery::new("SuperBizAgent routes", Some(&tokens));
    assert_eq!(words(&q), vec![(vec!["routes"], 1)]);
    let q = PathRelevanceQuery::new("SuperBizAgent", Some(&tokens));
    assert_eq!(words(&q).len(), 1);
}

#[test]
fn marks_empty_and_test_queries() {
    assert!(PathRelevanceQuery::new(" \t ", None).empty);
    assert!(PathRelevanceQuery::new("the", None).words.is_empty());
    assert!(!PathRelevanceQuery::new("the", None).empty);
    assert!(PathRelevanceQuery::new("Contest", None).is_test_query);
    assert!(PathRelevanceQuery::new("SPEC", None).is_test_query);
}
