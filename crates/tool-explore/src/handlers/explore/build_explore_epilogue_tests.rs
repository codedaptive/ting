// codechi:test rit
use super::{
    build_explore_epilogue::build_explore_epilogue,
    explore_test_fixture::{context, gather, project, ranked, section},
    flow::ExploreFlow,
    rendering::ExploreAllocation,
};
#[test]
fn a_small_tier_trim_gets_the_safe_explore_only_followup() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let mut s = section();
    s.clipped = true;
    let text = build_explore_epilogue(
        &context(&project, &g, &flow),
        &ranked(),
        &ExploreAllocation::default(),
        &[s],
        2000,
        1,
        false,
    )
    .unwrap();
    assert!(
        text.contains("Some file sections were trimmed for size."),
        "{text}"
    );
    assert!(
        text.contains("run another `explore` with those exact names for their source.")
    );
    assert!(!text.contains("`node`"));
}
#[test]
fn the_trim_note_uses_the_typed_listed_decision() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let mut s = section();
    s.clipped = true;
    let text = build_explore_epilogue(
        &context(&project, &g, &flow),
        &ranked(),
        &ExploreAllocation::default(),
        &[s],
        2000,
        1,
        true,
    )
    .unwrap();
    assert!(text.contains("run another `explore` (or `node`) with those exact names for their source."));
}
#[test]
fn indexed_file_counts_use_the_forks_grouping() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let mut ctx = context(&project, &g, &flow);
    ctx.budget = crate::explore::diagnostics::get_explore_output_budget(123456);
    let text = build_explore_epilogue(
        &ctx,
        &ranked(),
        &ExploreAllocation::default(),
        &[section()],
        3000,
        123456,
        false,
    )
    .unwrap();
    assert!(text.contains("~123,456 files indexed"), "{text}");
}
#[test]
fn a_tight_epilogue_never_exceeds_its_room() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let allocation = ExploreAllocation {
        cliffed: vec!["src/a.ts".into()],
        ..Default::default()
    };
    let text = build_explore_epilogue(
        &context(&project, &g, &flow),
        &ranked(),
        &allocation,
        &[],
        150,
        1,
        false,
    )
    .unwrap();
    assert!(::search::search::js_length(&text) <= 150);
    assert!(text.contains("alphaFlow:1"), "{text}");
}
