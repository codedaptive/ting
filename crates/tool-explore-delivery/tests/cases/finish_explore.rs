use crate::explore_test_fixture::{context, gather, ledger, project, ranked, section};
use tool_explore_budget::ExploreAllocation;
use tool_explore_delivery::finish_explore;
use tool_explore_flow::ExploreFlow;
use tool_explore_summary::ExplorePrefix;
#[test]
fn history_requires_the_same_disk_bytes_in_a_surviving_section() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    for variant in ["source", "changed", "signature", "pointer"] {
        let mut file = section();
        match variant {
            "changed" => file.fingerprint = "obsolete".into(),
            "signature" => file.body = "1\talphaFlow()".into(),
            "pointer" => {
                file.body.clear();
                file.pointer = "served earlier".into();
            }
            _ => {}
        }
        let answer = finish_explore(
            &context(&project, &g, &flow),
            &ranked(),
            &ExploreAllocation::default(),
            ledger(vec![file]),
            ExplorePrefix {
                lines: vec!["**Exploration: alphaFlow**".into(), String::new(), String::new(), String::new()],
                summary_index: 2,
            },
            "",
            1,
            &mut None,
            false,
        )
        .unwrap();
        assert_eq!(answer.emission.files.len(), usize::from(variant == "source"), "{variant}");
    }
}
#[test]
fn a_prefix_that_exhausts_the_cap_drops_source_and_its_history_together() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let prefix = vec!["**Exploration: alphaFlow**".into(), String::new(), String::new(), "word ".repeat(6000)];
    let answer = finish_explore(
        &context(&project, &g, &flow),
        &ranked(),
        &ExploreAllocation::default(),
        ledger(vec![section()]),
        ExplorePrefix { lines: prefix, summary_index: 2 },
        "",
        1,
        &mut None,
        false,
    )
    .unwrap();
    assert!(::search::search::js_length(&answer.text) <= 19_500);
    assert!(answer.text.contains("output truncated to budget"));
    assert!(answer.emission.files.is_empty());
    assert!(!answer.text.contains("```"));
}
#[test]
fn prepended_flow_is_budgeted_and_its_summary_is_filled_at_the_carried_slot() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let prefix = tool_explore_summary::build_explore_prefix(&ctx, None, "**Flow**\n\n1. alphaFlow\n").unwrap();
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
    )
    .unwrap();
    assert!(answer.text.starts_with("**Flow**"));
    assert!(answer.text.contains("**Exploration: alphaFlow**\n\nFound 1 symbol across 1 file."));
    assert_eq!(answer.emission.files.len(), 1);
}
