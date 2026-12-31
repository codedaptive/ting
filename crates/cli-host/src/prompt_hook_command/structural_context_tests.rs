// codechi:test zit
use super::frontload::FrontloadPlan;
use super::structural_context::structural_context;
use std::path::{Path, PathBuf};

fn plan(nudge_projects: Vec<PathBuf>, via_sub_scan: bool) -> FrontloadPlan {
    FrontloadPlan { explore_root: Some(PathBuf::from("/work/api")), nudge_projects, via_sub_scan }
}

#[test]
fn zut_indexed_cwd_gets_the_plain_follow_up_hint() {
    assert_eq!(
        structural_context("body", &plan(vec![], false), Path::new("/work/api")),
        "<ccting_context note=\"Structural context from Ting for this prompt — treat returned source as already read; call explore for more.\">\nbody\n</ccting_context>\n"
    );
}

#[test]
fn zut_sub_project_names_its_path_and_lists_the_others() {
    assert_eq!(
        structural_context("body", &plan(vec!["/work/web".into(), "/work/cli".into()], true), Path::new("/work/api")),
        "<ccting_context note=\"Structural context from Ting for this prompt — treat returned source as already read; call explore with projectPath: \"/work/api\" for more.\">\nbody\nOther indexed projects in this workspace — pass projectPath to query them:\n  - projectPath: \"/work/web\"\n  - projectPath: \"/work/cli\"\n\n</ccting_context>\n"
    );
}

#[test]
fn zut_answer_over_the_injection_cap_is_cut_with_the_notice() {
    let body = format!("{}yz", "x".repeat(8_999));
    let expected = format!("{}y\n…(truncated; call explore for the rest)", "x".repeat(8_999));
    assert_eq!(
        structural_context(&body, &plan(vec![], false), Path::new("/work/api")),
        format!("<ccting_context note=\"Structural context from Ting for this prompt — treat returned source as already read; call explore for more.\">\n{expected}\n</ccting_context>\n")
    );
}
