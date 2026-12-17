// codechi:test zit
use super::explore_test_fixture::ranked;
use super::observe_explore_selection::observe_explore_selection;
use super::rendering::ExploreAllocation;
use ::shared::NodeKind;
use crate::explore::diagnostics::get_explore_output_budget;
use crate::explore::diagnostics::ExploreDiagnostics;

#[test]
fn the_selection_reaches_the_report_with_its_kinds_floor_gate_and_allocation() {
    let mut diagnostics = ExploreDiagnostics::start(
        Some("json"),
        "q",
        "/repo",
        get_explore_output_budget(10),
        4,
        10,
    )
    .unwrap();
    let allocation = ExploreAllocation {
        allowances: vec![("src/a.ts".into(), 100)],
        cliffed: vec!["src/b.ts".into()],
        cliff_at: 3.0,
        pool: 500,
    };
    observe_explore_selection(&mut diagnostics, &ranked(), &allocation);
    let report = diagnostics.build_report("", 0, 0, 0);
    assert_eq!(report["files"].as_array().unwrap().len(), 1);
    assert_eq!(
        report["files"][0]["kinds"],
        format!("{}:1", NodeKind::Function)
    );
    assert_eq!(report["selection"]["scoreFloor"], 10.0);
    assert_eq!(report["selection"]["maxGraph"], 1.0);
    assert_eq!(report["allocation"]["pool"], 500);
    assert_eq!(
        report["allocation"]["cliffed"],
        serde_json::json!(["src/b.ts"])
    );
}
