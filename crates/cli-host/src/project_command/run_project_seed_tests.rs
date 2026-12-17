// codechi:test zut
use super::run_project_seed::run_project_seed;
use ::cli_support::ASCII_GLYPHS;
use std::path::Path;

mod integration {
    use super::*;

    #[test]
    fn a_missing_directory_is_an_error_and_starts_no_builder() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let (state_dir, cwd) = (Path::new("/nonexistent-ccting-seed/state"), Path::new("/"));
        let status = run_project_seed(state_dir, cwd, "/nonexistent-ccting-seed/x", None, &ASCII_GLYPHS, &mut out, &mut err);
        let printed = (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!(printed, (1, String::new(), "[ERR] No such directory: /nonexistent-ccting-seed/x\n".to_string()));
    }
}
