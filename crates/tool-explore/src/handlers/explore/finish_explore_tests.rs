// codechi:test rit
use super::{
    explore_prefix::ExplorePrefix,
    explore_test_fixture::{context, gather, ledger, project, ranked, section},
    finish_explore::finish_explore,
    flow::ExploreFlow,
    rendering::ExploreAllocation,
};
#[test]
fn rit_final_sections_and_the_delivery_proof_agree() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let answer = finish_explore(
        &context(&project, &g, &flow),
        &ranked(),
        &ExploreAllocation::default(),
        ledger(vec![section()]),
        ExplorePrefix {
            lines: vec![
                "**Exploration: alphaFlow**".into(),
                String::new(),
                String::new(),
                String::new(),
            ],
            summary_index: 2,
        },
        "",
        1,
        &mut None,
        false,
        &|_| true,
    )
    .unwrap();
    assert!(answer.text.contains("Found 1 symbol across 1 file."));
    assert_eq!(answer.emission.files.len(), 1);
    assert!(answer.text.ends_with("```\n"));
}
#[test]
fn rit_a_prefix_that_exhausts_the_cap_drops_source_and_its_history_together() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let prefix = vec![
        "**Exploration: alphaFlow**".into(),
        String::new(),
        String::new(),
        "word ".repeat(6000),
    ];
    let answer = finish_explore(
        &context(&project, &g, &flow),
        &ranked(),
        &ExploreAllocation::default(),
        ledger(vec![section()]),
        ExplorePrefix {
            lines: prefix,
            summary_index: 2,
        },
        "",
        1,
        &mut None,
        false,
        &|_| true,
    )
    .unwrap();
    assert!(::search::search::js_length(&answer.text) <= 19_500);
    assert!(answer.text.contains("output truncated to budget"));
    assert!(answer.emission.files.is_empty());
    assert!(!answer.text.contains("```"));
}
#[test]
fn rit_prepended_flow_is_budgeted_and_its_summary_is_filled_at_the_carried_slot() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let prefix = super::build_explore_prefix::build_explore_prefix(
        &ctx,
        None,
        "**Flow**\n\n1. alphaFlow\n",
        &|_| true,
    )
    .unwrap();
    let answer = finish_explore(
        &ctx,
        &ranked(),
        &ExploreAllocation::default(),
        ledger(vec![section()]),
        prefix,
        "",
        1,
        &mut None,
        false,
        &|_| true,
    )
    .unwrap();
    assert!(answer.text.starts_with("**Flow**"));
    assert!(answer
        .text
        .contains("**Exploration: alphaFlow**\n\nFound 1 symbol across 1 file."));
    assert_eq!(answer.emission.files.len(), 1);
}
