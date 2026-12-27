// codechi:test zut
use super::run_project_register::run_project_register;
use ::cli_support::ASCII_GLYPHS;

#[test]
fn zut_run_project_register_without_a_state_dir_answers_alone() {
    let mut out = Vec::new();
    let status = run_project_register(None, &ASCII_GLYPHS, &mut out);
    assert_eq!(
        (status, String::from_utf8(out).unwrap()),
        (0, "[OK] Registration is no longer needed, because a folder's chain comes from version control.\n".to_string())
    );
}
