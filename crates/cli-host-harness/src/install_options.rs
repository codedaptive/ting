//! `InstallOptions`: `install`'s parsed arguments.

use super::harness::Harness;
use super::install_location::InstallLocation;
use super::install_mode::InstallMode;

/// `targets` is `--target`'s list (None: pick from the detected harnesses), `mode` is `--mode` (None: `-y` or a
/// non-interactive run means `Both`, else ask), `yes` is `-y`/`--yes`, `no_place` is `--no-place`, `help` is
/// `-h`/`--help`.
pub struct InstallOptions {
    pub targets: Option<Vec<Harness>>,
    pub mode: Option<InstallMode>,
    pub location: InstallLocation,
    pub yes: bool,
    pub no_place: bool,
    pub help: bool,
}
