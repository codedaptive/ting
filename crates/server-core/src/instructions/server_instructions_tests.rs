// codechi:test zit
use super::SERVER_INSTRUCTIONS;
use crate::anchor::MISSING_PROJECT_PATH_TEXT;
use ::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_in_the_init_guidance() {
    let hint = format!("mention that the user can index it with `{PROGRAM_NAME} init` in that project.");
    assert!(
        SERVER_INSTRUCTIONS.contains(&hint),
        "{}",
        SERVER_INSTRUCTIONS.to_string()
    );
}

#[test]
fn starts_with_the_title_and_ends_with_one_newline() {
    assert!(SERVER_INSTRUCTIONS
        .starts_with("# Ting — code intelligence over an indexed knowledge graph\n"));
    assert!(SERVER_INSTRUCTIONS.ends_with(".\n"));
    assert!(!SERVER_INSTRUCTIONS.ends_with("\n\n"));
}

#[test]
fn states_the_required_project_path_answer_exactly() {
    assert!(
        SERVER_INSTRUCTIONS.contains(&format!("answered exactly `{MISSING_PROJECT_PATH_TEXT}`"))
    );
}

#[test]
fn keeps_the_fork_text_unescaped() {
    // The fork's template literal writes `\\t` and \` ; the text itself has a backslash-t and plain backticks.
    assert!(SERVER_INSTRUCTIONS.contains("the same `<n>\\t<line>` shape `Read` gives you"));
    assert!(!SERVER_INSTRUCTIONS.contains("\\`"));
    assert!(SERVER_INSTRUCTIONS
        .contains("## Focus\n\nA session may be started with `--focus <dir>` (repeatable;"));
    assert!(SERVER_INSTRUCTIONS.contains("\n## Limitations\n"));
}
