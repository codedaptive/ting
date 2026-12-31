// codechi:test zit
//! `fuzzy_candidates` with `limit: usize::MAX` and a field filter: the follow-up cap `max(limit * 2, 50)` applies
//! only without field filters (queries.ts:2020-2021), so with one it is never computed and every near name passing
//! the filter is looked up.

use super::candidate_filters::CandidateFilters;
use super::fuzzy_candidates::fuzzy_candidates;
use super::rank_fixture::{catalog, ids, node};
use crate::search::query::FieldFilters;

#[test]
fn with_a_path_filter_the_largest_limit_gives_every_near_hit_that_passes() {
    let nodes = [
        node("1", "getUser", "a.rs"),
        node("2", "getUsor", "b.rs"),
        node("3", "getUsers", "b.rs"),
        node("far", "setOther", "b.rs"),
    ];
    let filters = CandidateFilters {
        fields: Some(FieldFilters {
            paths: vec!["b.rs".into()],
            names: vec![],
        }),
        ..CandidateFilters::default()
    };
    // `getUsar` (7 units, distance 2): getUser 1, getUsor 1, getUsers 2; by distance, byte order kept. `b.rs` keeps
    // getUsor and getUsers; no stop short of usize::MAX.
    let got = fuzzy_candidates(&catalog(&nodes), "getUsar", &filters, usize::MAX, &|ids| super::rank_fixture::nodes_of(&nodes, ids)).unwrap();
    assert_eq!(ids(&got, |c| &c.id), ["2", "3"]);
}
