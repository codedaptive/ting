// codechi:test zit
//! `fuzzy_candidates`: the fork's edit-distance fallback over the catalog.

use super::candidate_filters::CandidateFilters;
use super::fuzzy_candidates::fuzzy_candidates;
use super::rank_fixture::{catalog, ids, node, of_kind};
use ::shared::Node;
use ::shared::NodeKind;
use crate::search::query::FieldFilters;

#[test]
fn names_within_the_distance_come_by_distance_then_name_order_scored_by_distance() {
    let nodes = [
        node("far", "getUsers", "a.rs"),
        node("zero", "getuser", "a.rs"),
        node("one-b", "getUsor", "a.rs"),
        node("one-a", "getUsar", "a.rs"),
        node("three", "getUserNames", "a.rs"),
    ];
    let got = fuzzy_candidates(
        &catalog(&nodes),
        "getUser",
        &CandidateFilters::default(),
        10,
        &|ids| super::rank_fixture::nodes_of(&nodes, ids),
    ).unwrap();
    // `getUser` is 7 long, so distance 2 is allowed; at distance 1 names go in byte order (`getUsar` < `getUsers`
    // < `getUsor`), and `getUserNames` is 5 away.
    assert_eq!(ids(&got, |c| &c.id), ["zero", "one-a", "far", "one-b"]);
    let scores: Vec<f64> = got.iter().map(|c| c.score).collect();
    assert_eq!(scores, [1.0, 0.5, 0.5, 0.5]);
}

#[test]
fn a_short_text_allows_one_edit() {
    let nodes = [node("1", "abcd", "a.rs"), node("2", "axxx", "a.rs")];
    let got = fuzzy_candidates(&catalog(&nodes), "abcx", &CandidateFilters::default(), 10, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(ids(&got, |c| &c.id), ["1"]);
}

#[test]
fn each_name_gives_five_nodes_and_the_limit_stops_the_scan() {
    let nodes: Vec<Node> = (0..7)
        .map(|i| node(&format!("n{i}"), "parse", &format!("f{i}.rs")))
        .chain([node("p", "parsx", "z.rs")])
        .collect();
    let got = fuzzy_candidates(&catalog(&nodes), "parse", &CandidateFilters::default(), 10, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(ids(&got, |c| &c.id), ["n0", "n1", "n2", "n3", "n4", "p"]);
    let got = fuzzy_candidates(&catalog(&nodes), "parse", &CandidateFilters::default(), 3, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(ids(&got, |c| &c.id), ["n0", "n1", "n2"]);

    let nodes: Vec<Node> = (1..=7).map(|i| Node {
        start_line: i,
        ..node(&format!("n{}", 8 - i), "parse", "same.rs")
    }).collect();
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let got = fuzzy_candidates(&catalog(&rows), "parse", &CandidateFilters::default(), 10, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
        assert_eq!(ids(&got, |c| &c.id), ["n7", "n6", "n5", "n4", "n3"], "reversed {reversed}");
    }
}

#[test]
fn without_field_filters_only_the_first_fifty_names_are_looked_up() {
    // 60 names one insertion from `abcde`, in byte order of the added character; the last 10 are classes.
    let added: Vec<char> = ('0'..='9').chain('A'..='Z').chain('a'..='x').collect();
    let nodes: Vec<Node> = added
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let n = node(&format!("n{i:02}"), &format!("abcde{c}"), "a.rs");
            if i >= 50 {
                of_kind(NodeKind::Class, n)
            } else {
                n
            }
        })
        .collect();
    let classes = CandidateFilters {
        kinds: vec![NodeKind::Class],
        ..CandidateFilters::default()
    };
    assert!(fuzzy_candidates(&catalog(&nodes), "abcde", &classes, 10, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap().is_empty());
    let with_fields = CandidateFilters {
        fields: Some(FieldFilters {
            paths: vec!["a.rs".into()],
            names: vec![],
        }),
        ..classes
    };
    let got = fuzzy_candidates(&catalog(&nodes), "abcde", &with_fields, 10, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(got.len(), 10);
    assert_eq!(got[0].id, "n50");
}
