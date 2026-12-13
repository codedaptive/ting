//! `dependents_summary`: the one-line blast radius of a file.

/// How many dependents the line names before `+N more`.
const SHOWN: usize = 8;

/// The fork's `depSummary`: `used by <n> file(s): <first eight>, +<rest> more`, or that no other indexed file
/// depends on it.
pub fn dependents_summary(dependents: &[String]) -> String {
    if dependents.is_empty() {
        return "no other indexed file depends on it".to_string();
    }
    let plural = if dependents.len() == 1 { "" } else { "s" };
    let shown = dependents[..dependents.len().min(SHOWN)].join(", ");
    let more = if dependents.len() > SHOWN {
        format!(", +{} more", dependents.len() - SHOWN)
    } else {
        String::new()
    };
    format!("used by {} file{plural}: {shown}{more}", dependents.len())
}
