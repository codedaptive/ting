//! `version_command`: the fork's `version` command (codegraph.ts:3446-3459 at `4fdda779`).

use ::cli_support_terminal::Glyphs;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

/// Runs `version`: help (`-h`/`--help` before `--`) on `out`, exit 0; otherwise the first other option before `--`
/// is commander's `error: unknown option` on `err`, and any positional argument (`-` and everything after `--`
/// included) its too-many-arguments error, exit 1 (the command takes none); otherwise `<version> (<commit>)` and a
/// newline on `out`, exit 0: the workspace version and the build's commit (`TESSERA_BUILD_COMMIT`, set by the
/// build script through ccvcslib, `unknown` when no commit could be found; MISSION Done 9,
/// docs/MISSION-tessera-2026-10-30.md:118, and spec rule 19, docs/SPEC-ting-server.md). A failed
/// write to `out` is exit 1. `cwd` and `glyphs` are unused: the version is
/// plain text, and the parameters keep the shape every command entry shares.
pub fn version_command(args: &[String], _cwd: &Path, _glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let options = || args.iter().take_while(|a| a.as_str() != "--");
    if options().any(|a| a == "-h" || a == "--help") {
        let help = format!(
            "Usage: {PROGRAM_NAME} version [options]\n\nPrint the installed Ting version (also: -v, --version)\n\n\
             Options:\n  -h, --help  display help for command\n"
        );
        return i32::from(write!(out, "{help}").is_err());
    }
    if let Some(option) = options().find(|a| a.starts_with('-') && a.as_str() != "-") {
        let _ = writeln!(err, "error: unknown option '{option}'");
        return 1;
    }
    // Only the first `--` is the marker; every other argument is a positional.
    let positionals = args.len() - usize::from(args.iter().any(|a| a == "--"));
    if positionals > 0 {
        let _ = writeln!(err, "error: too many arguments for 'version'. Expected 0 arguments but got {positionals}.");
        return 1;
    }
    i32::from(writeln!(out, "{} ({})", env!("CARGO_PKG_VERSION"), env!("TESSERA_BUILD_COMMIT")).is_err())
}
