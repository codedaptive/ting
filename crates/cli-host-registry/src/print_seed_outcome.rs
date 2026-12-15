//! `print_seed_outcome`: the line and exit code of one `project seed` outcome (fork
//! `worktree-lifecycle/cli.ts:97-155`, `printSeedOutcome` and `projectSeedExitCode`).

use ::builder_protocol::SeedOutcome;
use ::cli_support_terminal::Glyphs;
use std::io::Write;
use std::path::Path;

/// Prints `outcome` of seeding `absolute` and returns its exit code: `Seeded <root>` or `<root> already has an
/// index` on `out` with 0, `Could not seed <absolute>: no sibling worktree has an index` on `out` with 3, and
/// `Could not seed <absolute>: <message>` on `err` with 1.
pub(super) fn print_seed_outcome(
    outcome: &SeedOutcome,
    absolute: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    match outcome {
        SeedOutcome::Seeded { root } => {
            let _ = writeln!(out, "{} Seeded {root}", colors.paint(colors.green, glyphs.ok));
            0
        }
        SeedOutcome::AlreadyIndexed { root } => {
            let _ = writeln!(out, "{} {root} already has an index", colors.paint(colors.green, glyphs.ok));
            0
        }
        SeedOutcome::NoSibling => {
            let info = colors.paint(colors.blue, glyphs.info);
            let _ = writeln!(out, "{info} Could not seed {}: no sibling worktree has an index", absolute.display());
            3
        }
        SeedOutcome::Failed { message } => {
            let mark = colors.paint(colors.red, glyphs.err);
            let _ = writeln!(err, "{mark} Could not seed {}: {message}", absolute.display());
            1
        }
    }
}
