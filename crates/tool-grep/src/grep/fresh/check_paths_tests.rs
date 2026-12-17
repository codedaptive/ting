// codechi:test rit
use super::check_paths::check_paths;
use ::shared::Language;
use ::tool_support::text_search::RawHit;
use ::tool_support::project::test_project::TestProject;

#[test]
fn rit_missing_rows_are_changed_and_line_only_languages_are_recorded() {
    let p = TestProject::new(
        "grep-check-paths",
        &[("component.vue", Language::Vue, 0)],
        false,
    );
    std::fs::write(p.root().join("component.vue"), "content").unwrap();
    let hits = [
        RawHit {
            path: "missing".into(),
            line: 1,
            text: "a".into(),
            cut_surrogate: None,
            column: None,
        },
        RawHit {
            path: "component.vue".into(),
            line: 1,
            text: "a".into(),
            cut_surrogate: None,
            column: None,
        },
    ];
    let project = p.open();
    let checks = check_paths(project.graph().store(), p.root(), &hits).unwrap();
    assert!(checks.changed.contains("missing"));
    assert!(checks.line_only.contains("component.vue"));
}
