// codechi:test rit
use super::check_paths::check_paths;
use ::shared::Language;
use ::tool_support::text_search::RawHit;
use ::tool_support::project::test_project::TestProject;

#[test]
fn rit_missing_held_rows_are_changed_left_out_paths_never_and_line_only_languages_are_recorded() {
    let p = TestProject::new(
        "grep-check-paths",
        &[("component.vue", Language::Vue, 0)],
        false,
    );
    std::fs::write(p.root().join("component.vue"), "content").unwrap();
    let hits = ["missing", "left/missing", "component.vue"].map(|path| RawHit {
        path: path.into(),
        line: 1,
        text: "a".into(),
        cut_surrogate: None,
        column: None,
    });
    let project = p.open();
    let checks = check_paths(project.graph().store(), p.root(), &hits, &|path: &str| {
        !path.starts_with("left/")
    })
    .unwrap();
    assert!(checks.changed.contains("missing"));
    assert!(!checks.changed.contains("left/missing"));
    assert!(checks.line_only.contains("component.vue"));
}
