//! `parse_checkpoint_args`: Commander's parse of `checkpoint [path] [--fresh] [-j, --json]` (fork 4fdda779
//! extension.ts:25-29).

use cli_nav_snapshot::CheckpointArgs;
use cli_nav_support::parse_nav_args;

/// At most one operand; an unknown option or a second operand is Commander's error line, without a newline.
pub(crate) fn parse_checkpoint_args(args: &[String]) -> Result<CheckpointArgs, String> {
    let parsed = parse_nav_args("checkpoint", args, &["--fresh", "-j, --json"], 1)?;
    Ok(CheckpointArgs {
        fresh: parsed.options.contains_key("--fresh"),
        json: parsed.options.contains_key("--json"),
        help: parsed.options.contains_key("--help"),
        path: parsed.positionals.into_iter().next(),
    })
}
