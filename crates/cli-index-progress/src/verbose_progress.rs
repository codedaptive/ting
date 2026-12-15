//! Plain timestamped progress, using only sync-owned progress fields.

use super::format_number::format_number;
use ::cli_support_terminal::Glyphs;
use index_data::IndexPhase;
use index_data::IndexProgress;
use std::io::{self, Write};

/// Reports phase transitions, five-percentage-point steps, and bounded scanning counts.
/// `state` belongs to one index run, and `elapsed` is seconds since that run began.
pub fn verbose_progress(
    state: &mut (Option<IndexPhase>, i64), elapsed: f64, p: &IndexProgress,
    g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    if state.0 != Some(p.phase) {
        *state = (Some(p.phase), -1);
        writeln!(out, "[{elapsed:.1}s] Phase: {}", p.phase.progress_name())?;
    }
    if p.total > 0 {
        report_percentage(&mut state.1, elapsed, p, g, out)?;
    } else if p.current > 0 && (p.current % 1000 == 0 || p.current == 1) {
        writeln!(out, "[{elapsed:.1}s]   {} files found", format_number(p.current))?;
    }
    Ok(())
}

fn report_percentage(
    previous: &mut i64, elapsed: f64, p: &IndexProgress, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let percent = ((p.current as f64 / p.total as f64) * 100.0).floor() as i64;
    if percent >= *previous + 5 || p.current == p.total {
        *previous = percent;
        let file = p.current_file.as_ref().filter(|s| !s.is_empty())
            .map(|s| format!(" {} {s}", g.dash)).unwrap_or_default();
        writeln!(out, "[{elapsed:.1}s]   {}/{} ({percent}%){file}", p.current, p.total)?;
    }
    Ok(())
}
