//! The state a text answer names in its foot (SPEC-ting-server rule 53).
use super::{IndexLayer, NamedState, RawAnswer};

/// Rule 46's plain words for `incomplete-index`.
const INCOMPLETE: &str = "the index's last build or sync did not finish";
/// The words of the `cut-short` reason an unsettled read gives (rule 54), as the product names its limit:
/// `cut short by the index changing during all 3 reads`.
const UNSETTLED: &str = "cut short by the index changing";

/// The state `raw` names in text: its stream is stdout, or stderr when stdout has no non-blank line (grep's zero-hit
/// note, rule 53). The stream ends, past blank lines and a `Checkpoint:` footer with its `Note:` lines, with one or more
/// `Index: <revision> write <count>` lines (`no revision` for none); just above them its `Stale: <path>` lines, and
/// above those the completeness line when it has one (`Complete.` or `May be missing edges: ...`). Err says why
/// not: no `Index:` line at the end, one that does not parse, or a `Stale:` or `Index:` line anywhere else.
pub fn text_state(raw: &RawAnswer) -> Result<NamedState, String> {
    let on_stdout = raw.stdout.iter().any(|line| !line.trim().is_empty());
    let (lines, first) = if on_stdout { (&raw.stdout, 1) } else { (&raw.stderr, raw.stderr_line) };
    let mut end = back_over(lines, lines.len(), |line| line.trim().is_empty());
    let notes = back_over(lines, end, |line| line.starts_with("Note: "));
    if notes > 0 && lines[notes - 1].starts_with("Checkpoint: ") {
        end = back_over(lines, notes - 1, |line| line.trim().is_empty());
    }
    let index = back_over(lines, end, |line| line.starts_with("Index: "));
    if index == end {
        let stream = if on_stdout { "stdout" } else { "stderr" };
        return Err(format!("no `Index: <revision> write <count>` line ends its {stream}"));
    }
    let layers = lines[index..end]
        .iter()
        .enumerate()
        .map(|(at, line)| index_layer(line).ok_or(format!("line {}: not `Index: <revision> write <count>`", first + index + at)))
        .collect::<Result<Vec<_>, _>>()?;
    let stale_at = back_over(lines, index, |line| line.starts_with("Stale: "));
    let completeness = stale_at
        .checked_sub(1)
        .map(|at| lines[at].as_str())
        .filter(|line| *line == "Complete." || line.starts_with("May be missing edges: "));
    let body = stale_at - usize::from(completeness.is_some());
    if let Some(at) = lines[..body].iter().position(|line| line.starts_with("Stale: ") || index_layer(line).is_some()) {
        return Err(format!("line {}: a state line outside the foot (Stale lines go after the completeness line, before the Index lines)", first + at));
    }
    let said = completeness.unwrap_or_default();
    Ok(NamedState {
        layers,
        stale: lines[stale_at..index].iter().map(|line| line["Stale: ".len()..].to_string()).collect(),
        line: first + index,
        incomplete: said.contains(INCOMPLETE),
        unsettled: said.contains(UNSETTLED),
    })
}

/// The first index of the run of lines before `end` that all match `pred`.
fn back_over(lines: &[String], end: usize, pred: impl Fn(&str) -> bool) -> usize {
    let mut at = end;
    while at > 0 && pred(&lines[at - 1]) {
        at -= 1;
    }
    at
}

/// The layer an `Index: <revision> write <count>` line names.
fn index_layer(line: &str) -> Option<IndexLayer> {
    let (revision, writes) = line.strip_prefix("Index: ")?.rsplit_once(" write ")?;
    let writes = writes.parse().ok()?;
    let revision = (revision != "no revision").then(|| revision.to_string());
    Some(IndexLayer { revision, writes })
}
