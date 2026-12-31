// codechi:test rit
//! `search_score`: the rescoring arithmetic of the fork's `searchNodes` (queries.ts:1886-1904).

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::search::scoring::search_score;
use crate::search::scoring::PathRelevanceQuery;

fn node(name: &str, kind: NodeKind, file_path: &str) -> Node {
    Node {
        id: format!("{}:{name}", kind.as_str()),
        kind,
        name: name.to_string(),
        qualified_name: name.to_string(),
        file_path: file_path.to_string(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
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
fn damps_the_name_bonus_and_docks_the_path_when_deprioritized() {
    let q = "usage";
    let prepared = PathRelevanceQuery::new(q, None);
    let n = node(
        "usage",
        NodeKind::Function,
        "optional-skills/bodyfat/usage.ts",
    );
    // base 1 + function 10 + (basename 10 + full path 3 - 15) + round(80 * 0.75).
    assert_eq!(search_score(1.0, &n, q, &prepared, true), 69.0);
}

#[test]
fn rounds_the_damped_bonus_half_up() {
    let q = "auth";
    let prepared = PathRelevanceQuery::new(q, None);
    // The name contains the query: 10, damped 7.5 → 8. The path has no term and is docked 15.
    let n = node("myAuthService", NodeKind::Variable, "x/y.ts");
    assert_eq!(search_score(0.0, &n, q, &prepared, true), 2.0 - 15.0 + 8.0);
}
