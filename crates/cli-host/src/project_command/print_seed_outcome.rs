//! `print_seed_outcome`: the line and exit code of one `project seed` outcome (fork
//! `worktree-lifecycle/cli.ts:97-155`, `printSeedOutcome` and `projectSeedExitCode`).

use ::builder::SeedOutcome;
use ::cli_support::Glyphs;
use std::io::Write;
use std::path::Path;

pub(super) fn print_seed_outcome(
    answer: &Result<SeedOutcome, String>,
    absolute: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    match answer {
        Err(guidance) => {
            let _ = writeln!(out, "{guidance}");
            1
        }
        Ok(SeedOutcome::Seeded { root }) => {
            let _ = writeln!(out, "{} Seeded {root}", colors.paint(colors.green, glyphs.ok));
            0
        }
        Ok(SeedOutcome::AlreadyIndexed { root }) => {
            let _ = writeln!(out, "{} {root} already has an index", colors.paint(colors.green, glyphs.ok));
            0
        }
        Ok(SeedOutcome::NoSibling) => {
            let info = colors.paint(colors.blue, glyphs.info);
            let _ = writeln!(out, "{info} Could not seed {}: no sibling worktree has an index", absolute.display());
            3
        }
        Ok(SeedOutcome::Failed { message }) => {
            let mark = colors.paint(colors.red, glyphs.err);
            let _ = writeln!(err, "{mark} Could not seed {}: {message}", absolute.display());
            1
        }
    }
}
