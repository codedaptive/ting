use cli_index_actions::run_index;
use cli_index_progress::IndexOptions;
use ::cli_support_terminal::ASCII_GLYPHS;
use ::cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;
use graph_data::DEFAULT_INDEX_DIR;
use ::shared::PROGRAM_NAME;
use std::io::Cursor;

#[test]
fn rit_quiet_still_names_an_uninitialized_explicit_path_and_how_to_initialize_it() {
    let tmp = TempDir::new("cli-run-index");
    let options = IndexOptions { path: Some(tmp.path.to_string_lossy().into_owned()), quiet: true, ..IndexOptions::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run_index(&tmp.path, &options, false, &ServeEnv::default(), &ASCII_GLYPHS, &mut Cursor::new(""), &mut out, &mut err).unwrap();
    assert_eq!(status, 1);
    assert!(String::from_utf8(err).unwrap().contains("not initialized in"));
    assert!(String::from_utf8(out).unwrap().contains(&format!("Run \"{PROGRAM_NAME} init\" first")));
    assert!(!tmp.join(DEFAULT_INDEX_DIR).exists());
}
