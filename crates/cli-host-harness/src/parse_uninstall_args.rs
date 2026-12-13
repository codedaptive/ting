//! `parse_uninstall_args`: `uninstall`'s command line.

use super::uninstall_options::UninstallOptions;

/// Reads `-h`/`--help`. `-y`/`--yes` is accepted and ignored, since uninstall never asks; anything else is
/// an error (the message after `error: `).
pub fn parse_uninstall_args(args: &[String]) -> Result<UninstallOptions, String> {
    let mut opts = UninstallOptions { help: false };
    for arg in args {
        match arg.as_str() {
            "-y" | "--yes" => {}
            "-h" | "--help" => opts.help = true,
            _ => return Err(format!("unknown option '{arg}'")),
        }
    }
    Ok(opts)
}
