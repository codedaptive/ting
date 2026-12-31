// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::edge;
use super::super::rendering::explore_render_fixture_tests::{gather, sym};
use super::*;
use ::shared::EdgeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_exact_code_shaped_seeds_respect_focus_and_missing_names_stay_missing() {
    let fixture = TestProject::with_rows("seeds", &[sym("doWork", 1, 3)], &[], &[], false);
    let project = fixture.open();
    let mut g = gather();
    g.match_query = "doWork missingThing".into();
    seed_explore_names(&project, &mut g, None).unwrap();
    assert!(g.named_ids.contains("doWork"));
    assert_eq!(g.unresolved_names, ["missingThing"]);
    let mut excluded = gather();
    excluded.match_query = "doWork".into();
    seed_explore_names(&project, &mut excluded, Some(&["other/".into()])).unwrap();
    assert!(excluded.named_ids.is_empty());
}
#[test]
fn rit_tier_order_conserves_first_token_and_selected_pick_order_across_repeated_admission() {
    let mut primary = sym("handleWork", 1, 8);
    primary.id = "primary".into();
    let mut secondary = sym("handleWork", 10, 13);
    secondary.id = "secondary".into();
    let nodes = [
        secondary,
        sym("otherWork", 20, 24),
        primary,
        sym("caller", 40, 44),
    ];
    let fixture = TestProject::with_rows(
        "seed-order",
        &nodes,
        &[edge("caller", "secondary", EdgeKind::Calls)],
        &[],
        false,
    );
    let project = fixture.open();
    let mut g = gather();
    g.match_query = "handleWork otherWork handleWork".into();
    seed_explore_names(&project, &mut g, None).unwrap();
    assert_eq!(g.tier_order, ["primary", "secondary", "otherWork"]);
    assert_eq!(
        g.tier_order
            .iter()
            .cloned()
            .collect::<std::collections::HashSet<_>>(),
        g.tier_ids
    );
    g.match_query = "otherWork handleWork".into();
    seed_explore_names(&project, &mut g, None).unwrap();
    assert_eq!(g.tier_order, ["primary", "secondary", "otherWork"]);
    assert_eq!(g.tier_ids.len(), 3);
}
