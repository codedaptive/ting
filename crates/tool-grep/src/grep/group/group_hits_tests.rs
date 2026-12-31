// codechi:test rit
use super::group_hits::group_hits;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use crate::grep::fresh::PathChecks;
use ::tool_support::text_search::RawHit;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use serde_json::json;

#[test]
fn rit_strict_removes_questionable_incoming_calls_from_the_group() {
    let target = node("target", NodeKind::Function, "a.ts", Language::Typescript);
    let caller = node("caller", NodeKind::Function, "b.ts", Language::Typescript);
    let edge = Edge {
        source: "caller".into(),
        target: "target".into(),
        kind: EdgeKind::Calls,
        metadata: json!({"resolvedBy":"fuzzy"}).as_object().cloned(),
        line: None,
        column: None,
        provenance: None,
    };
    let p = TestProject::with_rows("grep-groups-strict", &[target, caller], &[edge], &[], false);
    let project = p.open();
    let hit = RawHit {
        path: "a.ts".into(),
        line: 1,
        text: "needle".into(),
        cut_surrogate: None,
        column: Some(0),
    };
    let checks = PathChecks::default();
    let regular = group_hits(project.graph().store(), &[hit.clone()], false, &checks).unwrap();
    assert_eq!(regular[0].in_degree, 1);
    assert_eq!(regular[0].questionable_in_degree, Some(1));
    let strict = group_hits(project.graph().store(), &[hit], true, &checks).unwrap();
    assert_eq!(strict[0].in_degree, 0);
    assert_eq!(strict[0].questionable_in_degree, None);
}

#[test]
fn rit_changed_paths_are_grouped_without_attribution_even_when_a_node_encloses_them() {
    let target = node("target", NodeKind::Function, "a.ts", Language::Typescript);
    let p = TestProject::with_rows("grep-groups-stale", &[target], &[], &[], false);
    let project = p.open();
    let hits = [
        RawHit {
            path: "a.ts".into(),
            line: 1,
            text: "one".into(),
            cut_surrogate: None,
            column: Some(0),
        },
        RawHit {
            path: "a.ts".into(),
            line: 2,
            text: "two".into(),
            cut_surrogate: None,
            column: Some(0),
        },
    ];
    let mut checks = PathChecks::default();
    checks.changed.insert("a.ts".into());
    let groups = group_hits(project.graph().store(), &hits, false, &checks).unwrap();
    assert_eq!(groups.len(), 1);
    assert!(groups[0].stale);
    assert!(groups[0].symbol.is_none());
    assert_eq!(groups[0].hits.len(), 2);
    assert_eq!(groups[0].hits[1].text, "two");
}
