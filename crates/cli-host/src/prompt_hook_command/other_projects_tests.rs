// codechi:test zit
use super::frontload::FrontloadPlan;
use super::other_projects::other_projects;
use std::path::PathBuf;

fn plan(nudge_projects: Vec<PathBuf>) -> FrontloadPlan {
    FrontloadPlan { explore_root: Some(PathBuf::from("/work/api")), nudge_projects, via_sub_scan: true }
}

#[test]
fn zut_no_nudge_projects_gives_nothing() {
    assert_eq!(other_projects(&plan(vec![])), "");
}

#[test]
fn zut_nudge_projects_are_listed_after_a_newline_in_order() {
    assert_eq!(
        other_projects(&plan(vec!["/work/web".into(), "/work/docs".into()])),
        "\nOther indexed projects in this workspace — pass projectPath to query them:\n  - projectPath: \"/work/web\"\n  - projectPath: \"/work/docs\"\n"
    );
}
