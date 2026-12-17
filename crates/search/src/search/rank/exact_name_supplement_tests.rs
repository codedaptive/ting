// codechi:test zit
//! `exact_name_supplement`: exact names always among the candidates.

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::exact_name_supplement::exact_name_supplement;
use super::rank_fixture::{catalog, ids, node, of_kind};
use ::shared::Node;
use ::shared::NodeKind;

fn hit(id: &str, score: f64) -> Candidate {
    Candidate {
        id: id.into(),
        score,
    }
}

#[test]
fn exact_names_ignoring_ascii_case_are_appended_at_the_best_score() {
    let nodes = [
        node("x", "getBeanDescriptor", "a.rs"),
        node("b1", "GETBEAN", "a.rs"),
        node("b2", "getBean", "b.rs"),
        node("e", "Éclair", "a.rs"),
    ];
    let mut results = vec![hit("x", 3.0), hit("b2", 1.0), hit("y", 7.5)];
    exact_name_supplement(
        &catalog(&nodes),
        "getbean  éclair x",
        &CandidateFilters::default(),
        &mut results,
    );
    // `b2` is already there; `éclair` differs from `Éclair` outside ASCII; `x` is too short.
    assert_eq!(ids(&results, |c| &c.id), ["x", "b2", "y", "b1"]);
    assert_eq!(results[3].score, 7.5);
}

#[test]
fn nothing_is_added_to_no_results_and_filters_and_the_cap_apply() {
    let mut nodes: Vec<Node> = (0..25)
        .map(|i| node(&format!("n{i}"), "run", "a.rs"))
        .collect();
    nodes.insert(0, of_kind(NodeKind::Class, node("c", "run", "a.rs")));
    let mut empty = Vec::new();
    exact_name_supplement(
        &catalog(&nodes),
        "run",
        &CandidateFilters::default(),
        &mut empty,
    );
    assert!(empty.is_empty());
    let functions = CandidateFilters {
        kinds: vec![NodeKind::Function],
        ..CandidateFilters::default()
    };
    let mut results = vec![hit("other", 2.0)];
    exact_name_supplement(&catalog(&nodes), "run", &functions, &mut results);
    assert_eq!(results.len(), 21);
    assert_eq!(
        (results[1].id.as_str(), results[20].id.as_str()),
        ("n0", "n19")
    );
}
