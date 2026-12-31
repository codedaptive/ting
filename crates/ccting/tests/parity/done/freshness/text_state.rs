//! The state a text answer names in its foot (SPEC-ting-server rule 53).
use super::{IndexLayer, NamedState, RawAnswer};

const INCOMPLETE: &str = "the index's last build or sync did not finish";
const FINISHING: &str = ", and a sync is finishing it";
/// The words of the `cut-short` reason an unsettled read gives (rule 54), as the product names its limit:
/// `cut short by the index changing during all 3 reads`.
const UNSETTLED: &str = "cut short by the index changing";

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
    let stale_end = index - usize::from(index > 0 && lines[index - 1].starts_with("Folder: "));
    let stale_at = back_over(lines, stale_end, |line| line.starts_with("Stale: "));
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
        stale: lines[stale_at..stale_end].iter().map(|line| line["Stale: ".len()..].to_string()).collect(),
        line: first + index,
        incomplete: said.split_once(INCOMPLETE).is_some_and(|(_, rest)| rest.contains(FINISHING)),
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
