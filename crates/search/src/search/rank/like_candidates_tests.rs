// codechi:test rit
//! `like_candidates`: the fork's LIKE fallback over the catalog.

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::like_candidates::like_candidates;
use super::rank_fixture::{catalog, ids, node, of_kind};
use ::shared::NodeKind;
use crate::search::query::FieldFilters;

fn like(nodes: &[::shared::Node], text: &str, filters: &CandidateFilters) -> Vec<Candidate> {
    like_candidates(&catalog(nodes), text, filters, 10, 0, &|ids| super::rank_fixture::nodes_of(nodes, ids)).unwrap()
}

#[test]
fn grades_order_by_grade_then_name_length_then_row() {
    let nodes = [
        node("q", "other", "src/signin.rs"),
        node("c", "doSignInNow", "a.rs"),
        node("b2", "signInWithX", "a.rs"),
        node("b1", "signInWith", "a.rs"),
        node("a", "signIn", "a.rs"),
        node("c2", "xSignIn", "a.rs"),
    ];
    let got = like(&nodes, "signIn", &CandidateFilters::default());
    assert_eq!(ids(&got, |c| &c.id), ["a", "b1", "b2", "c2", "c", "q"]);
    let scores: Vec<f64> = got.iter().map(|c| c.score).collect();
    assert_eq!(scores, [1.0, 0.9, 0.9, 0.8, 0.8, 0.7]);
}

#[test]
fn exact_is_case_sensitive() {
    let nodes = [node("2", "SIGNIN", "a.rs"), node("1", "signin", "b.rs")];
    let got = like(&nodes, "signin", &CandidateFilters::default());
    assert_eq!(ids(&got, |c| &c.id), ["1", "2"]);
    assert_eq!(got[1].score, 0.9);

    let nodes: Vec<_> = (1..=4).map(|i| ::shared::Node {
        start_line: i,
        ..node(&format!("n{}", 5 - i), "signin", "same.rs")
    }).collect();
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let got = like_candidates(&catalog(&rows), "signin", &CandidateFilters::default(), 2, 1, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
        assert_eq!(ids(&got, |c| &c.id), ["n3", "n2"], "reversed {reversed}");
    }
}

#[test]
fn an_ascii_word_in_no_name_or_qualified_run_answers_nothing_at_once() {
    // `ab_c` is in a name only through LIKE's `_` wildcard: the gate does not apply to it, so it is scanned.
    let nodes = [node("1", "abxc", "a.rs")];
    assert!(like(&nodes, "zzz", &CandidateFilters::default()).is_empty());
    assert_eq!(like(&nodes, "ab_c", &CandidateFilters::default()).len(), 1);
    // A run of a qualified name passes the gate: `a.rs::abxc` has the run `rs`.
    let got = like(&nodes, "rs", &CandidateFilters::default());
    assert_eq!((got.len(), got[0].score), (1, 0.7));
}

#[test]
fn filters_apply_before_offset_and_limit() {
    let nodes = [
        node("1", "alpha1", "a.rs"),
        of_kind(NodeKind::Class, node("2", "alpha2", "a.rs")),
        node("3", "alpha3", "b.rs"),
        node("4", "alpha4", "b.rs"),
    ];
    let filters = CandidateFilters {
        kinds: vec![NodeKind::Function],
        fields: Some(FieldFilters {
            paths: vec!["b.rs".into()],
            names: vec![],
        }),
        ..CandidateFilters::default()
    };
    let got = like_candidates(&catalog(&nodes), "alpha", &filters, 1, 1, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(ids(&got, |c| &c.id), ["4"]);
}
