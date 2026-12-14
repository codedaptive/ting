use project_fake::FakeProject;

#[test]
fn plain_index_error_writes_no_guidance() {
    let project = FakeProject::new("/fixture");
    let mut out = Vec::new();
    let result = cli_nav_support::answer_stale_layer(&project, true, false, &"failed", &mut out);
    assert_eq!(result.unwrap_err(), "failed");
    assert!(out.is_empty());
}
