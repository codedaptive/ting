use super::*;

/// One progress report of a new build: on the first, the build's header and, without `--verbose`, a dim rail line;
/// then the report's timestamped line under `--verbose` (`elapsed` seconds since the request was sent), or the
/// fork's line for a new phase.
pub(super) fn print_report(
    progress: &mut InitProgress, report: &IndexProgress, elapsed: f64, root: &Path, selected_dir: &Path, g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    if !progress.header {
        progress.header = true;
        print_header(root, selected_dir, g, out)?;
        if !progress.verbose {
            writeln!(out, "{}", g.colors.paint(g.colors.dim, g.rail))?;
        }
    }
    if progress.verbose {
        return verbose_progress(&mut progress.verbose_state, elapsed, report, g, out);
    }
    phase_line(&mut progress.last_phase, report, out)
}

/// The "Initialized in" line and the data-folder notice.
fn print_header(root: &Path, selected_dir: &Path, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    clack_log(ClackLevel::Success, &format!("Initialized in {}", root.display()), g, out)?;
    if let Some(notice) = init_data_dir_notice(selected_dir, &index_dir_name()) {
        clack_log(ClackLevel::Info, &notice, g, out)?;
    }
    Ok(())
}

/// The build's header unless `header_printed` (no progress report came), the builder's warnings on `err`, and the
/// build's summary.
pub(super) fn report_build(
    root: &Path, selected_dir: &Path, build: &BuildAnswer, header_printed: bool, g: &Glyphs, out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    if !header_printed {
        print_header(root, selected_dir, g, out)?;
    }
    for warning in &build.warnings {
        writeln!(err, "{} {warning}", g.warn)?;
    }
    print_index_result(&index_result_from_build_answer(build), true, LogStyle::Clack, g, out)
}
