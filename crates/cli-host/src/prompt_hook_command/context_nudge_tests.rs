// codechi:test zut
use super::context_nudge::context_nudge;
use std::path::PathBuf;

#[test]
fn zut_lists_projects_in_order_with_exact_format() {
    assert_eq!(context_nudge(&[PathBuf::from("/work/api"), PathBuf::from("/work/web")], "Indexed projects:"),
        "Indexed projects:\n  - projectPath: \"/work/api\"\n  - projectPath: \"/work/web\"\n");
}

#[test]
fn zut_empty_list_keeps_lead_and_terminating_newlines() {
    assert_eq!(context_nudge(&[], "Indexed projects:"), "Indexed projects:\n\n");
}
