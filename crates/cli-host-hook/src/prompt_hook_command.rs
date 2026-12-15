//! `prompt_hook_command`: the hidden `prompt-hook` command's entry.

use std::io::{Read, Write};
use std::path::Path;

use ::cli_support_terminal::Glyphs;

use cli_host_prompts::forward_prompt_hook;
use super::prompt_hook_help::prompt_hook_help;

/// `prompt-hook [-h|--help]`: Claude Code's `UserPromptSubmit` hook. Takes no arguments: help on `out` and 0, or an
/// unknown option or a positional reported on `err` as commander does, with 1, all without reading `input`.
/// Otherwise forwards the hook payload on `input` to the machine server (`forward_prompt_hook`), which front-loads
/// Ting context for it: only that context is written, on `out`, and nothing on `err`, always ending 0. `cwd`
/// is the process's working directory; when stdin is a terminal the caller passes an empty `input`, which the hook
/// answers with nothing.
pub fn prompt_hook_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    input: &mut dyn Read,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    // Commander answers a help option before it looks at any other argument.
    if args.iter().any(|a| a == "-h" || a == "--help") {
        let _ = out.write_all(prompt_hook_help().as_bytes());
        return 0;
    }
    if let Some(arg) = args.iter().find(|a| a.starts_with('-')) {
        let _ = writeln!(err, "error: unknown option '{arg}'");
        return 1;
    }
    if !args.is_empty() {
        let _ = writeln!(
            err,
            "error: too many arguments for 'prompt-hook'. Expected 0 arguments but got {}.",
            args.len()
        );
        return 1;
    }
    forward_prompt_hook(server, cwd, input, &|name| std::env::var(name).ok(), glyphs, out)
}
