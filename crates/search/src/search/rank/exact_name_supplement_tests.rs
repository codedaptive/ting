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
        &|ids| super::rank_fixture::nodes_of(&nodes, ids),
    ).unwrap();
    assert_eq!(ids(&results, |c| &c.id), ["x", "b2", "y", "b1"]);
    assert_eq!(results[3].score, 7.5);
}

#[test]
fn nothing_is_added_to_no_results_and_filters_and_the_cap_apply() {
    let mut nodes: Vec<Node> = (0..25)
        .map(|i| Node { start_line: i + 1, ..node(&format!("n{:02}", 24 - i), "run", "a.rs") })
        .collect();
    nodes.insert(0, of_kind(NodeKind::Class, node("c", "run", "a.rs")));
    let mut empty = Vec::new();
    exact_name_supplement(
        &catalog(&nodes),
        "run",
        &CandidateFilters::default(),
        &mut empty,
        &|ids| super::rank_fixture::nodes_of(&nodes, ids),
    ).unwrap();
    assert!(empty.is_empty());
    let functions = CandidateFilters {
        kinds: vec![NodeKind::Function],
        ..CandidateFilters::default()
    };
    let mut results = vec![hit("other", 2.0)];
    exact_name_supplement(&catalog(&nodes), "run", &functions, &mut results, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(results.len(), 21);
    assert_eq!(
        (results[1].id.as_str(), results[20].id.as_str()),
        ("n24", "n05")
    );
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let mut results = vec![hit("other", 2.0)];
        exact_name_supplement(&catalog(&rows), "run", &functions, &mut results, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
        assert_eq!(ids(&results, |c| &c.id), ["other", "n24", "n23", "n22", "n21", "n20", "n19", "n18", "n17", "n16", "n15", "n14", "n13", "n12", "n11", "n10", "n09", "n08", "n07", "n06", "n05"], "reversed {reversed}");
    }
}
