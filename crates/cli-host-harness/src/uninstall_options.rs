//! `UninstallOptions`: `uninstall`'s parsed arguments.

/// `help` is `-h`/`--help`. `-y`/`--yes` sets nothing: uninstall never asks.
pub struct UninstallOptions {
    pub help: bool,
}
