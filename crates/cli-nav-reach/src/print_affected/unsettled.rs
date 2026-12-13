use super::*;

/// The answer of a read whose every try saw a write: rule 54's `cut-short` completeness, with
/// rule 56's `incomplete-index` added from the last states seen, and those states, its lines on
/// `err` under `quiet`.
pub(super) fn print_unsettled(
    states: &[LayerState],
    json: bool,
    quiet: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    let mut completeness = unsettled_completeness();
    completeness.add_state(states, &[]);
    if json {
        let body = json!({
            "basis": BASIS,
            "completeness": completeness_json(&completeness),
            "indexState": index_state_json(states),
        });
        serde_json::to_writer_pretty(&mut *out, &body)?;
        return writeln!(out);
    }
    let lines = format!("{}\n{}", completeness_line(&completeness), index_state_line(states));
    if quiet {
        return writeln!(err, "{lines}");
    }
    writeln!(out, "{lines}")
}
