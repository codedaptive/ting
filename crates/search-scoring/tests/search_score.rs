//! `search_score`: the rescoring arithmetic of the fork's `searchNodes` (queries.ts:1886-1904).

use ::shared_model::Node;
use ::shared_model::NodeKind;
use search_scoring::search_score;
use search_scoring::PathRelevanceQuery;

fn node(name: &str, kind: NodeKind, file_path: &str) -> Node {
    let id = format!("{}:{name}", kind.as_str());
    search_rows::of_kind(kind, search_rows::node(&id, name, file_path))
}

#[test]
fn adds_kind_path_and_name_bonuses_to_the_base_score() {
    let q = "usage";
    let prepared = PathRelevanceQuery::new(q, None);
    let n = node("usage", NodeKind::Function, "apps/cli/usage.ts");
    // base 2.5 + function 10 + basename 10 + full path 3 (no directory hit) + whole-query exact name 80.
    assert_eq!(search_score(2.5, &n, q, &prepared, false), 105.5);
}

#[test]
fn rounds_the_damped_bonus_half_up() {
    let q = "auth";
    let prepared = PathRelevanceQuery::new(q, None);
    // The name contains the query: 10, damped 7.5 → 8. The path has no term and is docked 15.
    let n = node("myAuthService", NodeKind::Variable, "x/y.ts");
    assert_eq!(search_score(0.0, &n, q, &prepared, true), 2.0 - 15.0 + 8.0);
}
