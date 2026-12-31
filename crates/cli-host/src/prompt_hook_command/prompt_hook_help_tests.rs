// codechi:test rit
use super::prompt_hook_help::prompt_hook_help;
use shared::PROGRAM_NAME;

#[test]
fn zut_help_matches_commander_output() {
    assert_eq!(prompt_hook_help(), format!("Usage: {PROGRAM_NAME} prompt-hook [options]\n\nClaude UserPromptSubmit hook: inject Ting context for structural prompts (reads {{prompt,cwd}} JSON on stdin)\n\nOptions:\n  -h, --help  display help for command\n"));
}
