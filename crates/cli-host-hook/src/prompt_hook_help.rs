//! `prompt_hook_help`: the `prompt-hook --help` text.

use ::shared::PROGRAM_NAME;

/// What commander prints for the fork's `prompt-hook --help`: a command with no arguments and only the help option.
pub(super) fn prompt_hook_help() -> String {
    format!(
        "Usage: {PROGRAM_NAME} prompt-hook [options]\n\nClaude UserPromptSubmit hook: inject Ting context for \
         structural prompts (reads {{prompt,cwd}} JSON on stdin)\n\nOptions:\n  -h, --help  display help for command\n"
    )
}
