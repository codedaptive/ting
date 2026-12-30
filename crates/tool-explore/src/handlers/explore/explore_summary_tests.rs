// codechi:test rit
use super::{
    explore_summary::explore_summary,
    explore_test_fixture::{gather, ranked, section},
};
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
#[test]
fn only_surviving_source_counts_and_pinned_names_are_visible() {
    let mut g = gather();
    g.pinned.push("src/a.ts".into());
    assert_eq!(
        explore_summary(&g, &ranked(), &[section()], "", &|_| true),
        "Found 1 symbol across 1 file. 1 file pinned from the query."
    );
    let mut suppressed = section();
    suppressed.body.clear();
    assert!(!explore_summary(&g, &ranked(), &[suppressed], "", &|_| true)
        .contains("pinned from the query"));
}
#[test]
fn a_summary_with_no_source_counts_only_the_symbols_in_held_files() {
    let mut g = gather();
    g.subgraph.insert(node(
        "leftFlow",
        NodeKind::Function,
        "outside/left.ts",
        Language::Typescript,
    ));
    assert_eq!(
        explore_summary(&g, &ranked(), &[], "", &|path| path != "outside/left.ts"),
        "Found 1 symbol across 1 file."
    );
}
