use cli_index_actions::run_uninit;
use cli_index_progress::IndexOptions;
use crate::fixture::initialized;
use ::cli_support_terminal::ASCII_GLYPHS;
use ::cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;
use graph_data::DEFAULT_INDEX_DIR;
use std::io::Cursor;

#[test]
fn declining_the_confirmation_leaves_the_index_intact() {
    let tmp = TempDir::new("cli-uninit-cancel");
    initialized(&tmp);
    let mut out = Vec::new();
    let code = run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &ASCII_GLYPHS,
        &mut Cursor::new("n\n"), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(code, 0);
    assert!(String::from_utf8(out).unwrap().contains("permanently delete"));
    assert!(tmp.join(DEFAULT_INDEX_DIR).exists());
}

#[test]
fn rit_uninitialized_uninit_is_a_successful_no_op_without_reading_confirmation() {
    let tmp = TempDir::new("cli-uninit-missing"); let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &ASCII_GLYPHS,
        &mut Cursor::new("y\n"), &mut out, &mut Vec::new()).unwrap(), 0);
    assert!(String::from_utf8(out).unwrap().contains("Ting is not initialized in"));
    assert!(!tmp.join(DEFAULT_INDEX_DIR).exists());
}
