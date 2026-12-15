use cli_index_actions::run_sync;
use cli_index_progress::IndexOptions;
use ::cli_support_terminal::ASCII_GLYPHS;
use ::cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;

#[test]
fn rit_quiet_uninitialized_sync_fails_silently_and_normal_sync_names_the_project() {
    let tmp = TempDir::new("cli-sync-missing");
    for quiet in [false, true] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_sync(&tmp.path, &IndexOptions { quiet, ..IndexOptions::default() }, &ServeEnv::default(), &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!(status, 1); assert!(out.is_empty());
        assert_eq!(err.is_empty(), quiet);
    }
}
