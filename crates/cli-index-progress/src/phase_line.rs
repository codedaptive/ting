//! The fork's plain phase lines for a build's progress.

use index_data::{IndexPhase, IndexProgress};
use std::io::{self, Write};

/// Prints the phase's line (`Scanning files...`, `Parsing code...`, `Resolving refs...`,
/// `Linking dynamic dispatch...`), as the fork's plain
/// progress does, when `p` reports a phase other than `last`, and records that phase in `last`.
pub fn phase_line(last: &mut Option<IndexPhase>, p: &IndexProgress, out: &mut dyn Write) -> io::Result<()> {
    // Ting reports Storing on each batch flush, between Parsing reports; the fork's cold build reports no
    // storing phase. So Storing has no label: it prints nothing and leaves `last` as it was, and Parsing is not
    // repeated after it.
    let Some(line) = p.phase.label() else {
        return Ok(());
    };
    if *last == Some(p.phase) {
        return Ok(());
    }
    *last = Some(p.phase);
    writeln!(out, "{line}")
}
